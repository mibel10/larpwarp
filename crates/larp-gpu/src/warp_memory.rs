//! Launch-only pressure guard for the legacy WARP preset.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

const MIB: u64 = 1 << 20;
const ENTER: u64 = 384 * MIB;
const RECOVER: u64 = 640 * MIB;

fn pressured(previous: bool, available: Option<u64>) -> bool {
    // A transient failed query should not cause the cache to grow.
    available.map_or(previous, |bytes| {
        if previous {
            bytes < RECOVER
        } else {
            bytes <= ENTER
        }
    })
}

/// Sample at most once per second across both the streaming and cache paths.
pub fn under_pressure() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    if !*ENABLED.get_or_init(|| {
        larp_core::switch::on("LARP_WARP_ADAPTIVE_RAM")
            && matches!(
                std::env::var("LARP_WARP").as_deref(),
                Ok("1" | "bundled" | "system")
            )
    }) {
        return false;
    }
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    static NEXT: AtomicU64 = AtomicU64::new(0);
    static LOW: AtomicBool = AtomicBool::new(false);
    let t = EPOCH.get_or_init(Instant::now).elapsed().as_secs();
    let next = NEXT.load(Relaxed);
    if t >= next
        && NEXT
            .compare_exchange(next, t.saturating_add(1), Relaxed, Relaxed)
            .is_ok()
    {
        let old = LOW.load(Relaxed);
        let new = pressured(old, headroom());
        LOW.store(new, Relaxed);
        if old != new {
            tracing::info!(low = new, "WARP adaptive memory: pressure state changed");
        }
    }
    LOW.load(Relaxed)
}

#[cfg(windows)]
fn headroom() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut memory = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the initialized buffer is valid for the call.
    (unsafe { GlobalMemoryStatusEx(&mut memory) } != 0)
        .then(|| memory.ullAvailPhys.min(memory.ullAvailPageFile))
}

#[cfg(not(windows))]
fn headroom() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_does_not_flap_between_thresholds() {
        assert!(pressured(false, Some(384 * MIB)));
        assert!(!pressured(false, Some(500 * MIB)));
        assert!(pressured(true, Some(500 * MIB)));
        assert!(pressured(true, None));
        assert!(!pressured(true, Some(640 * MIB)));
    }
}
