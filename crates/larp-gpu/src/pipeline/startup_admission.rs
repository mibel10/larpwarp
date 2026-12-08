//! Conservative admission for the optional WARP staged menu.
use std::time::Duration;

pub(super) fn release_menu(waiting: u64, listed: bool, elapsed: Duration, frame: u64, last_first_use_plus_one: u64) -> bool {
    // No arbitrary timer-only bypass: require actual presented frames, and
    // keep the original wait if the title never presents a usable menu.
    waiting > 0 && listed && elapsed >= Duration::from_secs(3)
        && last_first_use_plus_one.checked_sub(1).is_some_and(|last| frame.saturating_sub(last) >= 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_releases_after_presented_frames_and_catalog_admission() {
        let ready = Duration::from_secs(3);
        assert!(release_menu(100, true, ready, 25, 14));
        assert!(!release_menu(0, true, ready, 25, 14));
        assert!(!release_menu(100, false, ready, 25, 14));
        assert!(!release_menu(100, true, Duration::from_secs(2), 25, 14));
        assert!(!release_menu(100, true, ready, 25, 15));
        assert!(!release_menu(100, true, ready, 25, 0));
        assert!(!release_menu(100, true, ready, 0, 14));
    }
}
