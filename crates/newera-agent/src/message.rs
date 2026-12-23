//! The conversation, in the shape the agent keeps and any provider translates.
//!
//! The loop speaks nobody's dialect: it keeps text, tool calls and results,
//! and each [`Provider`](crate::Provider) translates them into its own. What
//! only one provider understands (the model's thinking, the tool search that
//! runs on the server) stays a [`Block::Opaque`] and goes back exactly as it
//! came, because the API refuses (or drops the cache) when history changes.

use serde::Serialize;
use serde_json::Value;

/// Who speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

/// One turn: the person's request, the model's answer, the tools' results.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub role: Role,
    pub content: Vec<Block>,
}

impl Message {
    /// The person's request, as text.
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: vec![Block::Text(text.into())],
        }
    }
}

/// A piece of a message.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Text(String),
    /// The model asks to run a tool.
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    /// What the tool answered.
    ToolResult {
        tool_use_id: String,
        content: Vec<ResultPart>,
        is_error: bool,
    },
    /// A block only the provider understands, sent back as it came.
    Opaque(Value),
}

/// Part of a tool's answer.
#[derive(Debug, Clone, PartialEq)]
pub enum ResultPart {
    Text(String),
    /// A base64 image (the renders).
    Image {
        media_type: String,
        data: String,
    },
}

/// Why the model stopped talking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    /// It finished.
    EndTurn,
    /// It wants tool results to go on.
    ToolUse,
    /// It hit the call's `max_tokens`.
    MaxTokens,
    /// The provider's safety filters refused.
    Refusal,
    /// The server's own loop paused (server tools); sending again resumes it.
    PauseTurn,
    Other(String),
}

/// A call's tokens, split by what each kind costs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Usage {
    /// Input read without the cache.
    pub input: u64,
    /// Input read from the cache (the cheap part).
    pub cache_read: u64,
    /// Input written to the cache on this call (charged a little more).
    pub cache_write: u64,
    /// Output, thinking included.
    pub output: u64,
}

impl Usage {
    /// The call's whole prompt, cached or not.
    pub fn prompt(&self) -> u64 {
        self.input + self.cache_read + self.cache_write
    }

    pub fn add(&mut self, other: &Usage) {
        self.input += other.input;
        self.cache_read += other.cache_read;
        self.cache_write += other.cache_write;
        self.output += other.output;
    }
}

/// The answer to one call to the model.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    /// The message id at the provider (the key of the hosted service's books).
    pub id: String,
    /// The model that actually answered.
    pub model: String,
    pub content: Vec<Block>,
    pub stop: Stop,
    pub usage: Usage,
    /// Whether the provider said what the call used. A compatible gateway may
    /// leave it out; then `usage` is zero, and what a priced call cost is not
    /// known.
    pub usage_known: bool,
}

impl Reply {
    /// The tools the model asked for, in order.
    pub fn tool_uses(&self) -> impl Iterator<Item = (&str, &str, &Value)> {
        self.content.iter().filter_map(|b| match b {
            Block::ToolUse { id, name, input } => Some((id.as_str(), name.as_str(), input)),
            _ => None,
        })
    }

    /// The text the model wrote, joined.
    pub fn text(&self) -> String {
        self.content
            .iter()
            .filter_map(|b| match b {
                Block::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
