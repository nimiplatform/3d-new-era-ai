//! The switch, applied where everything leaves the process.
//!
//! Crash reports, sessions, logs and tool timings each have their own way out
//! of Sentry's client, and not all of them have a hook to drop one. Every one
//! of them goes through the transport, so this wraps it: with telemetry off,
//! an envelope is dropped before it is sent, whatever it holds.
//!
//! The crash reporter process (see `minidump` in `lib.rs`) has its own copy of
//! the switch, read when it started. Someone who turns telemetry off after
//! that has to be heard there too, so in that process the choice is read
//! again from the settings file before each envelope; it sends one, rarely.

use std::sync::Arc;
use std::time::Duration;

/// Wraps the transport `inner` makes.
pub(crate) struct Factory {
    pub(crate) inner: Arc<dyn sentry::TransportFactory>,
}

impl sentry::TransportFactory for Factory {
    fn create_transport_with_options(
        &self,
        options: sentry::TransportOptions,
    ) -> Arc<dyn sentry::Transport> {
        Arc::new(Gate {
            inner: self.inner.create_transport_with_options(options),
        })
    }
}

struct Gate {
    inner: Arc<dyn sentry::Transport>,
}

impl sentry::Transport for Gate {
    fn send_envelope(&self, envelope: sentry::Envelope) {
        if super::sending() {
            self.inner.send_envelope(envelope);
        }
    }

    fn flush(&self, timeout: Duration) -> bool {
        self.inner.flush(timeout)
    }

    fn shutdown(&self, timeout: Duration) -> bool {
        self.inner.shutdown(timeout)
    }
}
