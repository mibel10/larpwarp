//! Opt-in Windows software D3D12. Keep every real host capability check.
//! No changes to the process DLL search path or to System32.
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Error, Result};
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleW, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
    LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

#[derive(Clone, Copy)]
pub(crate) enum Mode {
    Bundled,
    System,
}

pub(crate) struct Runtime {
    mode: Mode,
    warp: PathBuf,
    core: Option<PathBuf>,
}

pub(crate) fn requested() -> Result<bool> {
    Ok(mode(std::env::var_os("LARP_WARP").as_deref())?.is_some())
}

pub(crate) fn prepare() -> Result<Option<Runtime>> {
    let value = std::env::var_os("LARP_WARP");
    let Some(mode) = mode(value.as_deref())? else {
        return Ok(None);
    };
    if super::host::on_wine() {
        return Err(error("LARP_WARP uses native Windows Direct3D; Wine/Proton is not supported"));
    }
    let (warp, core) = match mode {
        Mode::Bundled => {
            let exe = std::env::current_exe()
                .map_err(|e| error(format!("cannot locate larp.exe: {e}")))?;
            let dir = exe
                .parent()
                .ok_or_else(|| error("larp.exe has no parent directory"))?;
            let warp = dir.join("WARP").join("d3d10warp.dll");
            let core = dir.join("D3D12").join("D3D12Core.dll");
            for path in [&warp, &core] {
                if !path.is_file() {
                    return Err(error(format!(
                        "missing app-local runtime: {}",
                        path.display()
                    )));
                }
            }
            if std::env::var("LARP_AGILITY")
                .is_ok_and(|s| matches!(s.trim(), "0" | "off" | "system"))
            {
                return Err(error(
                    "bundled WARP needs the app-local Agility runtime; unset LARP_AGILITY=0",
                ));
            }
            (warp, Some(core))
        }
        Mode::System => (system_dir()?.join("d3d10warp.dll"), None),
    };
    // Preload the expected WARP by absolute path and retain its reference for
    // the process. Never try to replace another WARP already loaded.
    if let Some(h) = module("d3d10warp.dll") {
        require_path(h, &warp)?;
    } else {
        let path = wide(warp.as_os_str());
        // SAFETY: this is a live NUL-terminated absolute path. Dependencies are
        // resolved only beside this DLL and in System32.
        let h = unsafe {
            LoadLibraryExW(
                path.as_ptr(),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if h.is_null() {
            return Err(error(format!(
                "loading {}: {}",
                warp.display(),
                std::io::Error::last_os_error()
            )));
        }
        require_path(h, &warp)?;
    }
    Ok(Some(Runtime { mode, warp, core }))
}

fn mode(value: Option<&OsStr>) -> Result<Option<Mode>> {
    match value {
        None => Ok(None),
        Some(v) if v == "0" || v == "off" => Ok(None),
        Some(v) if v == "1" || v == "bundled" => Ok(Some(Mode::Bundled)),
        Some(v) if v == "system" => Ok(Some(Mode::System)),
        _ => Err(error("LARP_WARP accepts 0, 1 (bundled), or system")),
    }
}

impl Runtime {
    pub(crate) fn device(&self) -> Result<ID3D12Device> {
        // SAFETY: DXGI initializes COM wrappers; the output slot is writable.
        unsafe {
            let factory = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let adapter = factory.EnumWarpAdapter::<IDXGIAdapter1>()?;
            let desc = adapter.GetDesc1()?;
            if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) == 0 {
                return Err(error("DXGI did not return a software WARP adapter"));
            }
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut device)?;
            let device = device.ok_or_else(|| error("WARP did not create a D3D12 device"))?;
            if device.GetAdapterLuid() != desc.AdapterLuid {
                return Err(error(
                    "the D3D12 device did not use the requested WARP adapter",
                ));
            }
            require_path(
                module("d3d10warp.dll").ok_or_else(|| error("d3d10warp.dll not loaded"))?,
                &self.warp,
            )?;
            if let Some(path) = &self.core {
                require_path(
                    module("D3D12Core.dll")
                        .ok_or_else(|| error("Agility D3D12Core.dll not loaded"))?,
                    path,
                )?;
            }

            let sm = shader_model(&device)?;
            tracing::info!(
                mode = match self.mode { Mode::Bundled => "bundled", Mode::System => "system" },
                warp_path = %self.warp.display(),
                core_path = ?self.core,
                shader_model = %format!("{}.{}", sm >> 4, sm & 15),
                "verified WARP software adapter and loaded runtime"
            );
            if sm < 0x66 {
                return Err(error(format!(
                    "WARP reports SM {}.{}; LARP requires SM 6.6",
                    sm >> 4,
                    sm & 15
                )));
            }
            // The native adapter path intentionally rejects software drivers.
            // Register a separate cache domain only for the verified bundled WARP.
            if let Some(core) = &self.core {
                match cache_identity(&self.warp, core) {
                    Ok(identity) => {
                        crate::pipeline::set_windows_identity(Some(identity));
                        tracing::info!("WARP pipeline cache: bundled runtime fingerprint ready");
                    }
                    Err(error) => tracing::warn!(%error, "WARP pipeline cache: could not fingerprint runtime; disk cache disabled"),
                }
            }
            Ok(device)
        }
    }
}

// Key software blobs by the actual runtime bytes, the system loader and
// the CPU family/features. Hardware cache namespaces never change. A failed
// read leaves the old safe behavior; D3D12 still validates each cached blob.
fn cache_identity(warp: &Path, core: &Path) -> std::io::Result<crate::pipeline::WindowsIdentity> {
    use std::io::{self, Read};

    fn hash_file(hash: &mut blake3::Hasher, name: &[u8], path: &Path) -> io::Result<()> {
        let mut file = std::io::BufReader::new(std::fs::File::open(path)?);
        hash.update(name);
        hash.update(&file.get_ref().metadata()?.len().to_le_bytes());
        let mut chunk = [0u8; 16384];
        loop {
            let n = file.read(&mut chunk)?;
            if n == 0 {
                break;
            }
            hash.update(&chunk[..n]);
        }
        Ok(())
    }

    fn loaded_path(name: &str) -> io::Result<PathBuf> {
        let h = module(name).ok_or_else(|| io::Error::other(format!("{name} not loaded")))?;
        path_from_api(|buf| unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) })
            .map_err(io::Error::other)
    }

    let mut hash = blake3::Hasher::new();
    hash.update(b"larp-warp-bundled-pso-v1");
    if larp_shader::emit::warp_raster() {
        hash.update(b"warp-raster-checkpoint-v1");
    }
    hash_file(&mut hash, b"warp", warp)?;
    hash_file(&mut hash, b"core", core)?;
    hash_file(&mut hash, b"d3d12", &loaded_path("d3d12.dll")?)?;
    hash_file(&mut hash, b"dxgi", &loaded_path("dxgi.dll")?)?;
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::{__cpuid, __cpuid_count};
        let vendor = __cpuid(0);
        let signature = __cpuid(1);
        for word in [vendor.ebx, vendor.ecx, vendor.edx, signature.eax, signature.ecx, signature.edx] {
            hash.update(&word.to_le_bytes());
        }
        if vendor.eax >= 7 {
            let extended = __cpuid_count(7, 0);
            for word in [extended.ebx, extended.ecx, extended.edx] {
                hash.update(&word.to_le_bytes());
            }
        }
        hash.update(&[
            std::is_x86_feature_detected!("avx") as u8,
            std::is_x86_feature_detected!("avx2") as u8,
            std::is_x86_feature_detected!("avx512f") as u8,
        ]);
    }
    Ok(crate::pipeline::WindowsIdentity {
        adapter: *hash.finalize().as_bytes(),
        driver: 1, // Domain version; actual DLL identity is in the hash above.
        pix: crate::pix::capturing(),
    })
}

fn shader_model(device: &ID3D12Device) -> Result<i32> {
    for requested in (0x60..=0x6a).rev() {
        let mut model = D3D12_FEATURE_DATA_SHADER_MODEL {
            HighestShaderModel: D3D_SHADER_MODEL(requested),
        };
        // SAFETY: this feature uses the matching writable structure.
        let result = unsafe {
            device.CheckFeatureSupport(
                D3D12_FEATURE_SHADER_MODEL,
                (&mut model as *mut D3D12_FEATURE_DATA_SHADER_MODEL).cast(),
                size_of_val(&model) as u32,
            )
        };
        match result {
            Ok(()) => return Ok(model.HighestShaderModel.0),
            Err(e) if e.code() == E_INVALIDARG => (),
            Err(e) => return Err(e),
        }
    }
    Err(error("WARP does not report Shader Model 6.x support"))
}

fn error(msg: impl AsRef<str>) -> Error {
    Error::new(E_FAIL, msg.as_ref())
}
fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

fn module(name: &str) -> Option<HMODULE> {
    let name = wide(OsStr::new(name));
    // SAFETY: the string is NUL-terminated and lives through the call.
    let h = unsafe { GetModuleHandleW(name.as_ptr()) };
    (!h.is_null()).then_some(h)
}

fn path_from_api(call: impl FnOnce(&mut [u16]) -> u32) -> Result<PathBuf> {
    let mut text = vec![0u16; 32768];
    let n = call(&mut text) as usize;
    if n == 0 || n >= text.len() {
        return Err(error("Windows did not return the full runtime DLL path"));
    }
    Ok(OsString::from_wide(&text[..n]).into())
}

fn system_dir() -> Result<PathBuf> {
    // SAFETY: the vector is writable for its reported length.
    path_from_api(|buf| unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) })
}

fn require_path(h: HMODULE, expected: &Path) -> Result<()> {
    // SAFETY: a live borrowed module and a writable path buffer.
    let actual =
        path_from_api(|buf| unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) })?;
    let same = actual
        .canonicalize()
        .ok()
        .zip(expected.canonicalize().ok())
        .is_some_and(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str()));
    if !same {
        return Err(error(format!(
            "loaded {}, expected {}; refusing silent runtime fallback",
            actual.display(),
            expected.display()
        )));
    }
    Ok(())
}
