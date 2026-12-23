//! The desktop transport: sends a [`Wire`]'s request with `ureq`, on a thread
//! that can wait, and tries again when the provider is busy.

use std::time::Duration;

use crate::Reply;
use crate::provider::{ErrorKind, Provider, ProviderError, Turn, Wire, retryable};

/// Attempts per call, the first one included.
const ATTEMPTS: u32 = 4;

/// A [`Provider`] that speaks HTTP with what `wire` translates.
#[derive(Debug)]
pub struct Http<W> {
    wire: W,
    agent: ureq::Agent,
}

impl<W: Wire> Http<W> {
    pub fn new(wire: W) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            // The APIs' errors come with a body; the status is read here.
            .http_status_as_error(false)
            // A redirect would carry the key to wherever it points (ureq keeps
            // `x-api-key` across hosts): it fails instead, and the address is
            // fixed where it is set.
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(600)))
            .build()
            .into();
        Self { wire, agent }
    }

    pub fn wire(&self) -> &W {
        &self.wire
    }

    /// One attempt: the status, `retry-after` in seconds and the body. On an
    /// error, says whether the request may have reached the provider: then it
    /// may have charged, and trying again would charge twice.
    fn once(&self, turn: &Turn<'_>) -> Result<(u16, Option<u64>, String), (bool, String)> {
        let request = self.wire.build(turn);
        let mut call = self.agent.post(&request.url);
        for (name, value) in &request.headers {
            call = call.header(name, value);
        }
        let mut response = call
            .send(&request.body)
            .map_err(|e| (!never_arrived(&e), e.to_string()))?;
        let status = response.status().as_u16();
        let wait = response
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok());
        let text = response
            .body_mut()
            .with_config()
            .limit(64 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| (true, e.to_string()))?;
        Ok((status, wait, text))
    }
}

/// Whether the request certainly never reached the provider: the name did
/// not resolve, the connection did not open, the request did not finish
/// going out.
fn never_arrived(error: &ureq::Error) -> bool {
    use ureq::Timeout;
    matches!(
        error,
        ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
            | ureq::Error::BadUri(_)
            | ureq::Error::ConnectProxyFailed(_)
            | ureq::Error::Timeout(
                Timeout::Resolve | Timeout::Connect | Timeout::SendRequest | Timeout::SendBody
            )
    )
}

impl<W: Wire> Provider for Http<W> {
    fn name(&self) -> &'static str {
        self.wire.name()
    }

    fn send(&mut self, turn: &Turn<'_>) -> Result<Reply, ProviderError> {
        let mut last = ProviderError {
            kind: ErrorKind::Transport,
            message: "no attempt".to_owned(),
        };
        for attempt in 0..ATTEMPTS {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(2u64.pow(attempt)));
            }
            match self.once(turn) {
                Err((false, network)) => {
                    last = ProviderError {
                        kind: ErrorKind::Transport,
                        message: network,
                    };
                }
                // The answer got lost after the request went out: no retry, and
                // the caller counts the worst case as spent.
                Err((true, network)) => {
                    return Err(ProviderError {
                        kind: ErrorKind::Interrupted,
                        message: format!(
                            "the answer never arrived ({network}); the call may have been charged"
                        ),
                    });
                }
                Ok((status, wait, text)) => {
                    if status == 200 || !retryable(status) {
                        return self.wire.read(status, &text);
                    }
                    last = self.wire.read(status, &text).err().unwrap_or(last);
                    // Waiting only makes sense with an attempt left.
                    if let Some(seconds) = wait
                        && attempt + 1 < ATTEMPTS
                    {
                        std::thread::sleep(Duration::from_secs(seconds.min(60)));
                    }
                }
            }
        }
        Err(last)
    }
}
