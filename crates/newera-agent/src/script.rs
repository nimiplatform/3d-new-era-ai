//! A fake [`Provider`] that hands back recorded answers, with no network.
//!
//! This is how the loop is tested in CI: a script is the list of answers the
//! API would give, in its format (the same JSON `POST /v1/messages` returns),
//! and the script keeps the body of every request it received so the test can
//! check what would have gone over the wire.

use serde_json::Value;

use crate::Reply;
use crate::anthropic::{parse_reply, request_body};
use crate::provider::{ErrorKind, Provider, ProviderError, Turn};

/// Recorded answers, handed out in order.
#[derive(Debug, Default)]
pub struct Script {
    replies: std::collections::VecDeque<Result<Reply, ProviderError>>,
    /// The body of every request, as it would have gone to Anthropic.
    pub sent: Vec<Value>,
}

impl Script {
    /// A script of API answers, in JSON.
    ///
    /// # Panics
    ///
    /// If a recorded answer is not in the API's format: the script is wrong,
    /// not the agent.
    pub fn from_api(responses: impl IntoIterator<Item = Value>) -> Self {
        Self {
            replies: responses
                .into_iter()
                .map(|r| Ok(parse_reply(&r).expect("a recorded API response")))
                .collect(),
            sent: Vec::new(),
        }
    }

    /// Adds an error as the next answer.
    #[must_use]
    pub fn then_error(mut self, error: ProviderError) -> Self {
        self.replies.push_back(Err(error));
        self
    }

    /// Takes the next recorded answer without a request, for tests that drive
    /// the session step by step.
    pub fn replies_next(&mut self) -> Option<Reply> {
        self.replies.pop_front().and_then(Result::ok)
    }

    /// How many answers have not been asked for yet.
    pub fn left(&self) -> usize {
        self.replies.len()
    }
}

impl Provider for Script {
    fn name(&self) -> &'static str {
        "script"
    }

    fn send(&mut self, turn: &Turn<'_>) -> Result<Reply, ProviderError> {
        self.sent.push(request_body(turn));
        self.replies.pop_front().unwrap_or_else(|| {
            Err(ProviderError {
                kind: ErrorKind::Transport,
                message: "the script ran out".to_owned(),
            })
        })
    }
}

/// Helpers for writing short scripts.
pub mod reply {
    use serde_json::{Value, json};

    fn message(content: &[Value], stop: &str, usage: &Value) -> Value {
        json!({
            "id": "msg_script",
            "type": "message",
            "role": "assistant",
            "model": "claude-haiku-5-5",
            "content": content,
            "stop_reason": stop,
            "usage": usage,
        })
    }

    /// Typical usage of one step with a warm cache.
    pub fn usage() -> Value {
        json!({"input_tokens": 500, "cache_read_input_tokens": 30000, "cache_creation_input_tokens": 800, "output_tokens": 400})
    }

    /// The model asks for a tool.
    pub fn tool(id: &str, name: &str, input: &Value) -> Value {
        message(
            &[
                json!({"type": "thinking", "thinking": "", "signature": "sig"}),
                json!({"type": "tool_use", "id": id, "name": name, "input": input}),
            ],
            "tool_use",
            &usage(),
        )
    }

    /// The model finishes, saying what it did.
    pub fn done(text: &str) -> Value {
        message(
            &[json!({"type": "text", "text": text})],
            "end_turn",
            &usage(),
        )
    }

    /// An answer with another stop reason.
    pub fn stop(reason: &str) -> Value {
        message(&[], reason, &usage())
    }
}
