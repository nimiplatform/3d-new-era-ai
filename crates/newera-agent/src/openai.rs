//! APIs in `OpenAI`'s Chat Completions format: `OpenAI` itself, `OpenRouter`
//! and Ollama, which runs the model on the person's own machine.
//!
//! The format is poorer than Anthropic's, and the agent adapts:
//! - there is no server-side tool search, so every tool goes on every call
//!   (`OpenAI`'s automatic cache covers the repeated prefix);
//! - a tool's result is text only: an image becomes a notice;
//! - effort is not sent, because models without reasoning refuse the field;
//!   the model chosen is what decides it.

use serde_json::{Value, json};

use crate::provider::{ErrorKind, HttpRequest, ProviderError, Turn, Wire};
use crate::{Block, Message, Reply, ResultPart, Role, Stop, Usage};

/// Where the person points the assistant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    OpenAi,
    OpenRouter,
    /// Ollama on the person's own machine, with no key.
    Ollama,
}

impl Preset {
    pub fn base_url(self) -> &'static str {
        match self {
            Self::OpenAi => "https://api.openai.com/v1",
            Self::OpenRouter => "https://openrouter.ai/api/v1",
            Self::Ollama => "http://localhost:11434/v1",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::OpenAi => "openai",
            Self::OpenRouter => "openrouter",
            Self::Ollama => "ollama",
        }
    }
}

/// A provider in the Chat Completions format. The key is never printed.
#[derive(Clone)]
pub struct OpenAiCompatible {
    preset: Preset,
    base_url: String,
    key: Option<String>,
}

impl std::fmt::Debug for OpenAiCompatible {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiCompatible")
            .field("preset", &self.preset)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl OpenAiCompatible {
    /// `base_url` replaces the preset's address (Ollama on another port, a
    /// gateway of one's own).
    pub fn new(preset: Preset, key: Option<String>, base_url: Option<String>) -> Self {
        Self {
            preset,
            base_url: base_url
                .filter(|u| !u.trim().is_empty())
                .unwrap_or_else(|| preset.base_url().to_owned())
                .trim_end_matches('/')
                .to_owned(),
            key: key.map(|k| k.trim().to_owned()).filter(|k| !k.is_empty()),
        }
    }
}

/// The body of `POST /chat/completions`.
pub fn request_body(preset: Preset, turn: &Turn<'_>) -> Value {
    let mut messages = vec![json!({"role": "system", "content": turn.system})];
    for message in turn.messages {
        messages.extend(message_json(message));
    }
    let tools: Vec<Value> = turn
        .tools
        .iter()
        .map(|t| {
            json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.input_schema,
                },
            })
        })
        .collect();
    // OpenAI renamed the output cap; OpenRouter and Ollama keep the old
    // name.
    let limit = match preset {
        Preset::OpenAi => "max_completion_tokens",
        Preset::OpenRouter | Preset::Ollama => "max_tokens",
    };
    let mut body = json!({
        "model": turn.model,
        "messages": messages,
        "tools": tools,
    });
    body[limit] = json!(turn.max_tokens);
    body
}

/// One agent message becomes one or more Chat Completions messages: each tool
/// result is a `tool` message of its own.
fn message_json(message: &Message) -> Vec<Value> {
    match message.role {
        Role::User => {
            let mut out = Vec::new();
            let mut text = Vec::new();
            for block in &message.content {
                match block {
                    Block::Text(t) => text.push(t.clone()),
                    Block::ToolResult {
                        tool_use_id,
                        content,
                        is_error,
                    } => {
                        let said: Vec<String> = content
                            .iter()
                            .map(|p| match p {
                                ResultPart::Text(t) => t.clone(),
                                ResultPart::Image { .. } => {
                                    "[image rendered, not sent to this model]".to_owned()
                                }
                            })
                            .collect();
                        let mut said = said.join("\n");
                        if *is_error {
                            said = format!("ERROR: {said}");
                        }
                        out.push(
                            json!({"role": "tool", "tool_call_id": tool_use_id, "content": said}),
                        );
                    }
                    Block::ToolUse { .. } | Block::Opaque(_) => {}
                }
            }
            if !text.is_empty() {
                out.push(json!({"role": "user", "content": text.join("\n")}));
            }
            out
        }
        Role::Assistant => {
            let text: Vec<&str> = message
                .content
                .iter()
                .filter_map(|b| match b {
                    Block::Text(t) => Some(t.as_str()),
                    _ => None,
                })
                .collect();
            let calls: Vec<Value> = message
                .content
                .iter()
                .filter_map(|b| match b {
                    Block::ToolUse { id, name, input } => Some(json!({
                        "id": id,
                        "type": "function",
                        "function": {"name": name, "arguments": input.to_string()},
                    })),
                    _ => None,
                })
                .collect();
            let mut m = json!({
                "role": "assistant",
                "content": if text.is_empty() { Value::Null } else { json!(text.join("\n")) },
            });
            if !calls.is_empty() {
                m["tool_calls"] = json!(calls);
            }
            vec![m]
        }
    }
}

/// Reads the answer of `POST /chat/completions`.
///
/// It reads a successful answer only, one that may have been charged: when it
/// cannot be read, the error says so ([`ErrorKind::Interrupted`]).
pub fn parse_reply(body: &Value) -> Result<Reply, ProviderError> {
    let bad = |what: &str| ProviderError {
        kind: ErrorKind::Interrupted,
        message: format!("answer without {what}; the call may have been charged"),
    };
    let choice = body
        .get("choices")
        .and_then(|c| c.get(0))
        .ok_or_else(|| bad("choices"))?;
    let message = choice.get("message").ok_or_else(|| bad("message"))?;
    let mut content = Vec::new();
    if let Some(text) = message.get("content").and_then(Value::as_str)
        && !text.trim().is_empty()
    {
        content.push(Block::Text(text.to_owned()));
    }
    let calls = message
        .get("tool_calls")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (i, call) in calls.iter().enumerate() {
        let function = call.get("function").cloned().unwrap_or_default();
        let raw = function
            .get("arguments")
            .and_then(Value::as_str)
            .unwrap_or("{}");
        // An argument that is not JSON goes to the tool as it is: the tool
        // refuses and says why, and the model corrects itself.
        let input = serde_json::from_str(raw).unwrap_or_else(|_| json!({"_invalid_json": raw}));
        content.push(Block::ToolUse {
            id: call
                .get("id")
                .and_then(Value::as_str)
                .map_or_else(|| format!("call_{i}"), str::to_owned),
            name: function
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            input,
        });
    }
    let refused = message
        .get("refusal")
        .and_then(Value::as_str)
        .is_some_and(|r| !r.trim().is_empty());
    // A cut-off or filtered answer ends the session even when it carries tool
    // calls, which may be cut off too. Ollama sometimes answers `stop` along
    // with tool calls: those it means.
    let stop = match choice.get("finish_reason").and_then(Value::as_str) {
        _ if refused => Stop::Refusal,
        Some("length") => Stop::MaxTokens,
        Some("content_filter") => Stop::Refusal,
        _ if !calls.is_empty() => Stop::ToolUse,
        Some("stop") | None => Stop::EndTurn,
        Some("tool_calls") => Stop::ToolUse,
        Some(other) => Stop::Other(other.to_owned()),
    };
    let usage = body.get("usage").cloned().unwrap_or_default();
    let count = |v: &Value, field: &str| v.get(field).and_then(Value::as_u64).unwrap_or(0);
    let usage_known = ["prompt_tokens", "completion_tokens"]
        .iter()
        .all(|f| usage.get(*f).and_then(Value::as_u64).is_some());
    let prompt = count(&usage, "prompt_tokens");
    let cached = usage
        .get("prompt_tokens_details")
        .map_or(0, |d| count(d, "cached_tokens"))
        .min(prompt);
    Ok(Reply {
        id: body
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        model: body
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        content,
        stop,
        usage: Usage {
            input: prompt - cached,
            cache_read: cached,
            cache_write: 0,
            output: count(&usage, "completion_tokens"),
        },
        usage_known,
    })
}

fn error_from(status: u16, body: &str) -> ProviderError {
    let said = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| {
            v.get("error")
                .and_then(|e| e.get("message").or(Some(e)))
                .map(|m| m.as_str().map_or_else(|| m.to_string(), str::to_owned))
        })
        .unwrap_or_else(|| body.chars().take(300).collect());
    ProviderError {
        kind: match status {
            401 | 403 => ErrorKind::Auth,
            429 | 500..=599 => ErrorKind::Busy,
            _ => ErrorKind::BadRequest,
        },
        message: format!("HTTP {status}: {said}"),
    }
}

impl Wire for OpenAiCompatible {
    fn name(&self) -> &'static str {
        self.preset.name()
    }

    fn build(&self, turn: &Turn<'_>) -> HttpRequest {
        let mut headers = vec![("content-type".to_owned(), "application/json".to_owned())];
        if let Some(key) = &self.key {
            headers.push(("authorization".to_owned(), format!("Bearer {key}")));
        }
        if self.preset == Preset::OpenRouter {
            // OpenRouter asks the application to name itself.
            headers.push(("x-title".to_owned(), "3D New Era AI".to_owned()));
        }
        HttpRequest {
            url: format!("{}/chat/completions", self.base_url),
            headers,
            body: request_body(self.preset, turn).to_string(),
        }
    }

    fn read(&self, status: u16, body: &str) -> Result<Reply, ProviderError> {
        if status != 200 {
            return Err(error_from(status, body));
        }
        // A 200 may have been charged: an answer that cannot be read still cost.
        let value: Value = serde_json::from_str(body).map_err(|e| ProviderError {
            kind: ErrorKind::Interrupted,
            message: format!("unreadable answer ({e}); the call may have been charged"),
        })?;
        parse_reply(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{Effort, ToolLoading, ToolSpec};

    fn turn_body(preset: Preset, messages: &[Message]) -> Value {
        let tools = vec![ToolSpec {
            name: "home".into(),
            description: "reads the project".into(),
            input_schema: json!({"type": "object", "properties": {}}),
        }];
        request_body(
            preset,
            &Turn {
                model: "gpt-x",
                effort: Effort::Low,
                max_tokens: 500,
                system: "system",
                tools: &tools,
                loading: &ToolLoading::All,
                messages,
                clear_tool_results: false,
            },
        )
    }

    /// System prompt first, tools as functions, the output cap under the name
    /// each one accepts, and no effort.
    #[test]
    fn the_body_is_chat_completions() {
        let b = turn_body(Preset::OpenAi, &[Message::user("hi")]);
        assert_eq!(b["messages"][0]["role"], "system");
        assert_eq!(b["messages"][1]["content"], "hi");
        assert_eq!(b["tools"][0]["function"]["name"], "home");
        assert_eq!(b["max_completion_tokens"], 500);
        assert!(b.get("reasoning_effort").is_none());
        let b = turn_body(Preset::Ollama, &[Message::user("hi")]);
        assert_eq!(b["max_tokens"], 500);
    }

    /// A tool round trip in their format: the call with its arguments as text,
    /// each result in a `tool` message, the image replaced by a notice.
    #[test]
    fn a_tool_round_trip_speaks_their_format() {
        let reply = parse_reply(&json!({
            "id": "chatcmpl-1",
            "model": "gpt-x",
            "choices": [{"finish_reason": "tool_calls", "message": {"role": "assistant", "content": null,
                "tool_calls": [{"id": "call_1", "type": "function", "function": {"name": "home", "arguments": "{\"detail\":\"summary\"}"}}]}}],
            "usage": {"prompt_tokens": 1000, "completion_tokens": 20, "prompt_tokens_details": {"cached_tokens": 800}}
        }))
        .unwrap();
        assert_eq!(reply.stop, Stop::ToolUse);
        assert_eq!(
            reply.usage,
            Usage {
                input: 200,
                cache_read: 800,
                cache_write: 0,
                output: 20
            }
        );
        let (id, name, input) = reply.tool_uses().next().unwrap();
        assert_eq!(
            (id, name, input["detail"].as_str()),
            ("call_1", "home", Some("summary"))
        );

        let history = vec![
            Message::user("what is there?"),
            Message {
                role: Role::Assistant,
                content: reply.content.clone(),
            },
            Message {
                role: Role::User,
                content: vec![Block::ToolResult {
                    tool_use_id: "call_1".into(),
                    content: vec![
                        ResultPart::Text("{}".into()),
                        ResultPart::Image {
                            media_type: "image/png".into(),
                            data: "AAAA".into(),
                        },
                    ],
                    is_error: false,
                }],
            },
        ];
        let b = turn_body(Preset::OpenRouter, &history);
        let m = b["messages"].as_array().unwrap();
        assert_eq!(
            m[2]["tool_calls"][0]["function"]["arguments"],
            "{\"detail\":\"summary\"}"
        );
        assert_eq!(m[3]["role"], "tool");
        assert_eq!(m[3]["tool_call_id"], "call_1");
        assert!(m[3]["content"].as_str().unwrap().contains("image"));
    }

    #[test]
    fn stops_and_errors_are_read() {
        let stop = |finish: &str| {
            parse_reply(
                &json!({"choices": [{"finish_reason": finish, "message": {"content": "x"}}]}),
            )
            .unwrap()
            .stop
        };
        assert_eq!(stop("stop"), Stop::EndTurn);
        assert_eq!(stop("length"), Stop::MaxTokens);
        assert_eq!(stop("content_filter"), Stop::Refusal);
        let reply = |finish: &str, message: Value| {
            parse_reply(&json!({"choices": [{"finish_reason": finish, "message": message}]}))
                .unwrap()
        };
        let call = json!([{"id": "c", "type": "function", "function": {"name": "home", "arguments": "{}"}}]);
        // A refusal comes with no content and `stop`.
        assert_eq!(
            reply(
                "stop",
                json!({"content": null, "refusal": "I can't help with that."})
            )
            .stop,
            Stop::Refusal
        );
        // A cut-off answer is not a tool call to run.
        assert_eq!(
            reply("length", json!({"tool_calls": call})).stop,
            Stop::MaxTokens
        );
        assert_eq!(
            reply("content_filter", json!({"tool_calls": call})).stop,
            Stop::Refusal
        );
        // Ollama's `stop` with tool calls means the calls.
        assert_eq!(
            reply("stop", json!({"tool_calls": call})).stop,
            Stop::ToolUse
        );
        // Usage left out is not usage of zero.
        assert!(!reply("stop", json!({"content": "x"})).usage_known);
        // A 200 that cannot be read may have been charged.
        assert_eq!(
            parse_reply(&json!({})).unwrap_err().kind,
            ErrorKind::Interrupted
        );
        let e = error_from(401, r#"{"error":{"message":"Incorrect API key"}}"#);
        assert_eq!(e.kind, ErrorKind::Auth);
        assert!(e.message.contains("Incorrect API key"));
    }

    /// Ollama with no key sends no `Authorization`; the key never shows in
    /// `Debug`.
    #[test]
    fn keys_go_only_where_they_belong() {
        let tools = [];
        let turn = Turn {
            model: "llama",
            effort: Effort::Low,
            max_tokens: 10,
            system: "s",
            tools: &tools,
            loading: &ToolLoading::All,
            messages: &[],
            clear_tool_results: false,
        };
        let local = OpenAiCompatible::new(Preset::Ollama, None, None).build(&turn);
        assert!(local.headers.iter().all(|(h, _)| h != "authorization"));
        assert_eq!(local.url, "http://localhost:11434/v1/chat/completions");
        let remote = OpenAiCompatible::new(Preset::OpenAi, Some("sk-secret".into()), None);
        assert!(!format!("{remote:?}").contains("secret"));
        assert!(
            remote
                .build(&turn)
                .headers
                .contains(&("authorization".to_owned(), "Bearer sk-secret".to_owned()))
        );
    }
}
