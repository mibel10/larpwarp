//! Resource defaults for CPU rendering: pipeline compilation and storage
//! decompression compete with WARP and the game for CPU time and physical RAM.
//! Explicit tuning continues to override these conservative defaults.

use std::ffi::OsStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub pipeline_workers: usize,
    pub pipeline_blob_queue_bytes: u64,
    pub storage_workers: usize,
    pub staging_bytes: u64,
}

pub fn from_environment(ram_gib: Option<u64>) -> Option<Budget> {
    for_config(std::env::var_os("LARP_WARP").as_deref(), ram_gib)
}

fn for_config(warp: Option<&OsStr>, ram_gib: Option<u64>) -> Option<Budget> {
    let active = warp.is_some_and(|v| v == "1" || v == "bundled" || v == "system");
    if !active {
        return None;
    }
    match ram_gib {
        // Windows rounds down the installed memory after reservations, so a
        // 4 GiB laptop may report 3 here. Treat a failed query conservatively.
        None | Some(0..=4) => Some(Budget {
            pipeline_workers: 1,
            pipeline_blob_queue_bytes: 32 << 20,
            storage_workers: 1,
            staging_bytes: 16 << 20,
        }),
        Some(5..=8) => Some(Budget {
            pipeline_workers: 2,
            pipeline_blob_queue_bytes: 64 << 20,
            storage_workers: 2,
            staging_bytes: 32 << 20,
        }),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_gib_warp_reserves_headroom_for_rendering() {
        for mode in ["1", "bundled", "system"] {
            for ram in [None, Some(3), Some(4)] {
                let b = for_config(Some(OsStr::new(mode)), ram).unwrap();
                assert_eq!(
                    (b.pipeline_workers, b.pipeline_blob_queue_bytes, b.storage_workers, b.staging_bytes),
                    (1, 32 << 20, 1, 16 << 20)
                );
            }
        }
    }

    #[test]
    fn changes_neither_hardware_nor_high_memory_defaults() {
        assert_eq!(for_config(None, Some(4)), None);
        assert_eq!(for_config(Some(OsStr::new("0")), Some(4)), None);
        assert_eq!(for_config(Some(OsStr::new("garbage")), Some(4)), None);
        assert_eq!(for_config(Some(OsStr::new("1")), Some(9)), None);
        let medium = for_config(Some(OsStr::new("1")), Some(8)).unwrap();
        assert_eq!(
            (
                medium.pipeline_workers,
                medium.pipeline_blob_queue_bytes,
                medium.storage_workers,
                medium.staging_bytes
            ),
            (2, 64 << 20, 2, 32 << 20)
        );
    }
}
