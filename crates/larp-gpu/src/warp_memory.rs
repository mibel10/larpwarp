//! Launch-only pressure guard for the legacy WARP preset.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

const MIB: u64 = 1 << 20;
#[derive(Clone, Copy)]
struct Memory {
    total: u64,
    available: u64,
}

fn pressured(previous: bool, memory: Option<Memory>) -> bool {
    // Retain the state if a transient query fails.
    memory.map_or(previous, |memory| {
        let (enter, recover) = if memory.total <= 4096 * MIB {
            (512 * MIB, 768 * MIB)
        } else {
            (384 * MIB, 640 * MIB)
        };
        if previous {
            memory.available < recover
        } else {
            memory.available <= enter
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
fn headroom() -> Option<Memory> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut memory = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the initialized buffer is valid for the call.
    (unsafe { GlobalMemoryStatusEx(&mut memory) } != 0)
        .then(|| Memory {
            total: memory.ullTotalPhys,
            available: memory.ullAvailPhys.min(memory.ullAvailPageFile),
        })
}

#[cfg(not(windows))]
fn headroom() -> Option<Memory> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_does_not_flap_between_thresholds() {
        let memory = |mb| Some(Memory { total: 8192 * MIB, available: mb * MIB });
        assert!(pressured(false, memory(384)));
        assert!(!pressured(false, memory(500)));
        assert!(pressured(true, memory(500)));
        assert!(pressured(true, None));
        assert!(!pressured(true, memory(640)));
    }

    #[test]
    fn four_gib_enters_pressure_earlier_and_waits_to_recover() {
        let memory = |mb| Some(Memory { total: 4096 * MIB, available: mb * MIB });
        assert!(!pressured(false, memory(513)));
        assert!(pressured(false, memory(512)));
        assert!(pressured(true, memory(640)));
        assert!(!pressured(true, memory(768)));
        assert!(!pressured(false, None));
    }
}
