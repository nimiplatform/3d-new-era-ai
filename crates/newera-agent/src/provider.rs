//! Who answers: the [`Provider`] trait and what a call carries (decision A3).
//!
//! Each provider is a [`Wire`]: [`Anthropic`](crate::anthropic::Anthropic)
//! (with the person's own key, or `NewEraHosted`, the credits proxy) and
//! [`OpenAiCompatible`](crate::openai::OpenAiCompatible) (APIs in `OpenAI`'s
//! format, Ollama's among them).

use serde::Serialize;
use serde_json::Value;

use crate::{Message, Reply};

/// How much the model thinks and how many tools it calls at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    Medium,
    High,
}

impl Effort {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

impl std::str::FromStr for Effort {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            other => Err(format!("effort {other}: low, medium or high")),
        }
    }
}

/// A tool as the model sees it: name, description and input schema.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// How the tools reach the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolLoading {
    /// All loaded on every call (with the cache, they become cheap reads).
    All,
    /// Only the listed ones load; the model finds the others with the
    /// provider's tool search (`defer_loading` at Anthropic).
    Deferred { always: Vec<String> },
}

/// Everything a call carries. The order and text of `system` and `tools`
/// never change within a session: that is what lets the cache work.
#[derive(Debug, Clone, Copy)]
pub struct Turn<'a> {
    pub model: &'a str,
    pub effort: Effort,
    pub max_tokens: u32,
    pub system: &'a str,
    pub tools: &'a [ToolSpec],
    pub loading: &'a ToolLoading,
    pub messages: &'a [Message],
    /// Let the provider clear old tool results from the conversation as it
    /// grows (Anthropic's context editing); others ignore it.
    pub clear_tool_results: bool,
}

/// What went wrong with a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError {
    pub kind: ErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// Key missing or refused.
    Auth,
    /// The request is wrong (400): our error, no point in repeating it.
    BadRequest,
    /// Rate limit or overloaded provider, after the retries.
    Busy,
    /// Network, timeout, unreadable answer, before the request arrived.
    Transport,
    /// The request went out and the answer got lost: the provider may have
    /// charged.
    Interrupted,
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for ProviderError {}

/// A model provider. It gets the whole conversation on every call (the API is
/// stateless) and hands back the answer already translated into the agent's
/// format.
///
/// On the desktop the call blocks the agent's thread. In a browser the same
/// request goes out through `fetch`: that is why each provider keeps its
/// translation (pure functions, which compile to WASM) apart from transport.
pub trait Provider {
    /// A short name for reports: `anthropic`, `script`…
    fn name(&self) -> &'static str;

    fn send(&mut self, turn: &Turn<'_>) -> Result<Reply, ProviderError>;
}

/// An HTTP request ready to go, without saying how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// The translation between the agent and a provider's API: builds the
/// request and reads the answer, with no IO. The desktop sends the request
/// with `ureq` ([`crate::http::Http`]); the browser, with `fetch`. Both use the
/// same translation, and it compiles to WASM.
pub trait Wire {
    /// A short name for reports and telemetry: `anthropic`, `openai`…
    fn name(&self) -> &'static str;

    fn build(&self, turn: &Turn<'_>) -> HttpRequest;

    /// Reads the answer (status and body) as the model's reply, or the error it
    /// describes.
    fn read(&self, status: u16, body: &str) -> Result<Reply, ProviderError>;
}

impl<W: Wire + ?Sized> Wire for Box<W> {
    fn name(&self) -> &'static str {
        (**self).name()
    }

    fn build(&self, turn: &Turn<'_>) -> HttpRequest {
        (**self).build(turn)
    }

    fn read(&self, status: u16, body: &str) -> Result<Reply, ProviderError> {
        (**self).read(status, body)
    }
}

/// Whether it is worth trying again: timeout, rate limit, overload and
/// server failures.
pub fn retryable(status: u16) -> bool {
    matches!(status, 408 | 409 | 429 | 500..=599)
}
