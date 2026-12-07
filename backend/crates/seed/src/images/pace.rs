//! Per-system pacing of the image-source calls: at least [`MIN_GAP`] between two calls to
//! the same system (the Pixabay and Openverse rows allow 100 requests per 60 s).

use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;

use tokio::time::Instant;

use simian_domain::systems::System;

pub const MIN_GAP: Duration = Duration::from_millis(600);

/// Asked to wait before every call to an image-source system.
pub trait Pacer {
    fn wait(&self, system: System) -> impl Future<Output = ()>;
}

/// The production pacer: sleeps until `gap` has passed since the previous call. It reads
/// `tokio::time::Instant`, so a test with a paused tokio clock controls its time (T-5).
pub struct MinGapPacer {
    gap: Duration,
    next: Mutex<HashMap<System, Instant>>,
}

impl MinGapPacer {
    pub fn new(gap: Duration) -> MinGapPacer {
        MinGapPacer {
            gap,
            next: Mutex::new(HashMap::new()),
        }
    }
}

impl Pacer for MinGapPacer {
    async fn wait(&self, system: System) {
        let now = Instant::now();
        let at = {
            let mut next = self.next.lock().unwrap_or_else(|e| e.into_inner());
            let at = next
                .get(&system)
                .copied()
                .filter(|t| *t > now)
                .unwrap_or(now);
            next.insert(system, at + self.gap);
            at
        };
        if at > now {
            tokio::time::sleep(at - now).await;
        }
    }
}
