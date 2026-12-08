//! Backpressure for the asynchronous disk writer on low-memory WARP hosts.

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub(super) struct WriteBudget {
    limit: u64,
    usage: Mutex<Usage>,
    room: Condvar,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Usage {
    pub(crate) bytes: u64,
    pub(crate) peak: u64,
    pub(crate) waits: u64,
    pub(crate) waited: Duration,
    pub(crate) skipped_for_frame: u64,
}

pub(super) struct Permit {
    budget: Arc<WriteBudget>,
    bytes: u64,
}

impl WriteBudget {
    pub(super) fn new(limit: u64) -> Self {
        Self { limit, usage: Mutex::default(), room: Condvar::new() }
    }

    pub(super) fn usage(&self) -> Usage {
        *self.usage.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn reserve(self: &Arc<Self>, bytes: u64, may_wait: bool) -> Option<Permit> {
        // Admit a single oversized blob once earlier writes have drained.
        // Producers must wait outside the pending-map lock used by the writer.
        let full = |usage: &mut Usage| usage.bytes != 0 && bytes > self.limit.saturating_sub(usage.bytes);
        let mut usage = self.usage.lock().unwrap_or_else(|e| e.into_inner());
        if full(&mut usage) {
            if !may_wait {
                usage.skipped_for_frame += 1;
                return None;
            }
            usage.waits += 1;
            let began = Instant::now();
            usage = self.room.wait_while(usage, full).unwrap_or_else(|e| e.into_inner());
            usage.waited += began.elapsed();
        }
        usage.bytes += bytes;
        usage.peak = usage.peak.max(usage.bytes);
        Some(Permit { budget: self.clone(), bytes })
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        let mut usage = self.budget.usage.lock().unwrap_or_else(|e| e.into_inner());
        usage.bytes -= self.bytes;
        self.budget.room.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{TryRecvError, channel};
    use std::thread;

    #[test]
    fn full_queue_waits_and_oversized_blob_runs_alone() {
        let budget = Arc::new(WriteBudget::new(10));
        let first = budget.reserve(6, true).unwrap();
        let second = budget.reserve(4, true).unwrap();
        let (sent, received) = channel();
        let writer_budget = budget.clone();
        let oversize = thread::spawn(move || sent.send(writer_budget.reserve(12, true).unwrap()).unwrap());

        let deadline = Instant::now() + Duration::from_secs(5);
        while budget.usage().waits == 0 {
            assert!(Instant::now() < deadline, "producer did not reach the backpressure wait");
            thread::sleep(Duration::from_millis(1));
        }
        drop(first);
        assert!(matches!(received.try_recv(), Err(TryRecvError::Empty)));
        drop(second);
        let large = received.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(budget.usage().bytes, 12);
        assert_eq!(budget.usage().peak, 12);
        assert_eq!(budget.usage().waits, 1);
        oversize.join().unwrap();

        // A job abandoned before reaching the writer still releases its room.
        drop(large);
        assert_eq!(budget.usage().bytes, 0);
        assert_eq!(budget.reserve(10, true).unwrap().bytes, 10);
        assert_eq!(budget.usage().bytes, 0);
    }
}
