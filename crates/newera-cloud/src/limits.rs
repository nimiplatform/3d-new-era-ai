//! Counting how often something is asked, to say no after too many.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Requests per key within a window, in memory: a restart forgets, which is
/// fine for keeping a mailbox from being flooded. Each key keeps the window it
/// is counted in, so pruning for one never forgets another's.
#[derive(Debug, Clone, Default)]
pub struct Limiter(Arc<Mutex<HashMap<String, Counted>>>);

/// A key's window, and when it was asked within it.
type Counted = (Duration, Vec<Instant>);

impl Limiter {
    /// Counts one more for `key`, or says no when `most` were already asked
    /// within `window`.
    ///
    /// # Panics
    ///
    /// If another thread panicked while holding the counts.
    pub fn allow(&self, key: &str, most: usize, window: Duration) -> bool {
        let now = Instant::now();
        let mut held = self.0.lock().expect("limits");
        // Forget what no window can see any more, now and then: each key by
        // its own window.
        if held.len() > 10_000 {
            held.retain(|_, (kept, times)| times.iter().any(|t| now.duration_since(*t) < *kept));
        }
        let (kept, times) = held
            .entry(key.to_owned())
            .or_insert_with(|| (window, Vec::new()));
        *kept = window;
        times.retain(|t| now.duration_since(*t) < window);
        if times.len() >= most {
            return false;
        }
        times.push(now);
        true
    }

    /// Takes back the last one counted for `key`: what it was counted for
    /// did not happen.
    ///
    /// # Panics
    ///
    /// If another thread panicked while holding the counts.
    pub fn give_back(&self, key: &str) {
        if let Some((_, times)) = self.0.lock().expect("limits").get_mut(key) {
            times.pop();
        }
    }
}

/// The address a request came from: Cloudflare's header, the proxy's, or
/// `unknown`.
#[must_use]
pub fn client(headers: &axum::http::HeaderMap) -> String {
    headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .split(',')
        .next()
        .unwrap_or("unknown")
        .trim()
        .to_owned()
}

/// New accounts one address may open in a day: what keeps anything given to
/// a new account (the free renders) from being farmed.
pub const NEW_ACCOUNTS_PER_DAY: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;

    /// What was counted for something that did not happen comes back.
    #[test]
    fn a_count_given_back_frees_its_place() {
        let limits = Limiter::default();
        let day = Duration::from_hours(24);
        assert!(limits.allow("new-account:a", 1, day));
        assert!(!limits.allow("new-account:a", 1, day));
        limits.give_back("new-account:a");
        assert!(
            limits.allow("new-account:a", 1, day),
            "the place is free again"
        );
        limits.give_back("never-counted");
    }

    /// Pruning a full map for a key with a short window keeps a key whose
    /// own, longer window still sees it (a day's new accounts).
    #[test]
    fn pruning_keeps_each_key_by_its_own_window() {
        let limits = Limiter::default();
        let day = Duration::from_hours(24);
        assert!(limits.allow("new-account:a", 1, day));
        {
            let mut held = limits.0.lock().unwrap();
            let old = Instant::now().checked_sub(Duration::from_hours(2)).unwrap();
            held.get_mut("new-account:a").unwrap().1[0] = old;
            for i in 0..10_001 {
                held.insert(format!("filler-{i}"), (Duration::from_secs(1), vec![old]));
            }
        }
        // A short-window call prunes the map; the day's key is two hours old.
        assert!(limits.allow("mail:x", 5, Duration::from_hours(1)));
        assert!(
            !limits.allow("new-account:a", 1, day),
            "the day's count survived the pruning"
        );
        assert!(limits.0.lock().unwrap().len() < 100, "the stale keys went");
    }

    #[test]
    fn the_limit_is_per_key() {
        let limits = Limiter::default();
        let hour = Duration::from_secs(3600);
        assert!(limits.allow("a", 2, hour));
        assert!(limits.allow("a", 2, hour));
        assert!(!limits.allow("a", 2, hour));
        assert!(limits.allow("b", 2, hour));
    }
}
