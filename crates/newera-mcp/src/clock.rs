//! The time, for the tools: the page's clock in a browser, where std's
//! panics ("time not implemented on this platform"), and std's elsewhere.

/// Milliseconds since the Unix epoch.
pub(crate) fn now_ms() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    /// The tools' clock agrees with the one the desktop's sessions use.
    #[test]
    fn the_tools_read_the_same_clock_as_the_sessions() {
        let before = newera_core::collab::now_ms();
        let now = super::now_ms();
        let after = newera_core::collab::now_ms();
        assert!(
            before <= now && now <= after,
            "{before} <= {now} <= {after}"
        );
    }
}
