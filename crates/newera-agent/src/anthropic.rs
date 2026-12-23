//! Anthropic's Messages API, over plain HTTP (decision A4: there is no
//! official SDK for Rust).
//!
//! Two halves. [`request_body`] and [`parse_reply`] translate between the
//! agent and the API's documented format; they are pure functions and compile
//! to WASM. [`Anthropic`] puts both into a [`Wire`](crate::provider::Wire): the
//! desktop sends the request with `ureq` ([`crate::http::Http`]), the browser
//! with `fetch`.
//!
//! What the body carries, and why:
//! - a fixed `system` and `tools` in a stable order, each with `cache_control`
//!   at its end: the ~30 thousand tokens of tools are written to the cache on
//!   the first call and read, at 1/20 of the price, on the next ones;
//! - `cache_control` at the top of the body: automatic caching follows the
//!   conversation as it grows, step by step;
//! - `output_config.effort` instead of a thinking budget, and no
//!   `temperature` (API version `2026-10-21` refuses it);
//! - with deferred tools, the server's BM25 tool search and `defer_loading`
//!   on the tools that are not loaded up front.

use serde_json::{Value, json};

use crate::provider::{ErrorKind, HttpRequest, ProviderError, ToolLoading, Turn, Wire};
use crate::{Block, Message, Reply, ResultPart, Role, Stop, Usage};

/// The API version this format follows.
pub const API_VERSION: &str = "2026-10-21";
pub const DEFAULT_BASE_URL: &str = "https://api.anthropic.com";
/// The project's proxy (credits, `NewEraHosted`): the same format, charged to
/// the account's balance.
pub const HOSTED_BASE_URL: &str = "https://mcp.3dneweraai.com/ai";
/// Tool search in natural language (the other variant takes a regex).
const TOOL_SEARCH: (&str, &str) = ("tool_search_tool_bm25_20251119", "tool_search_tool_bm25");

fn ephemeral() -> Value {
    json!({"type": "ephemeral"})
}

/// The body of `POST /v1/messages` for this call.
/// The beta that context editing needs.
pub const CONTEXT_BETA: &str = "context-management-2025-06-27";
/// Old tool results are cleared once a request carries this many input
/// tokens: the system prompt and the tools take about 39,000, so a
/// conversation of about 21,000 more, a few renders and reads.
pub const CLEAR_TRIGGER: u64 = 60_000;
/// The latest tool results always kept.
pub const CLEAR_KEEP: u64 = 4;
/// Clearing breaks the cache after the point it clears: it is only done
/// when it takes at least this many tokens away.
pub const CLEAR_AT_LEAST: u64 = 10_000;

pub fn request_body(turn: &Turn<'_>) -> Value {
    let mut tools: Vec<Value> = Vec::with_capacity(turn.tools.len() + 1);
    let always: &[String] = match turn.loading {
        ToolLoading::All => &[],
        ToolLoading::Deferred { always } => always,
    };
    let deferring = matches!(turn.loading, ToolLoading::Deferred { .. });
    if deferring {
        tools.push(json!({"type": TOOL_SEARCH.0, "name": TOOL_SEARCH.1}));
    }
    for tool in turn.tools {
        let mut t = json!({
            "name": tool.name,
            "description": tool.description,
            "input_schema": tool.input_schema,
        });
        if deferring && !always.contains(&tool.name) {
            t["defer_loading"] = json!(true);
        }
        tools.push(t);
    }
    // The cache marker goes on the last tool loaded up front: a deferred one
    // cannot carry `cache_control` (the API answers 400).
    if let Some(last) = tools
        .iter_mut()
        .rev()
        .find(|t| t.get("defer_loading").is_none())
    {
        last["cache_control"] = ephemeral();
    }
    let mut body = json!({
        "model": turn.model,
        "max_tokens": turn.max_tokens,
        "system": [{"type": "text", "text": turn.system, "cache_control": ephemeral()}],
        "tools": tools,
        "messages": turn.messages.iter().map(message_json).collect::<Vec<_>>(),
        "output_config": {"effort": turn.effort.as_str()},
        "cache_control": ephemeral(),
    });
    if turn.clear_tool_results {
        body["context_management"] = json!({"edits": [{
            "type": "clear_tool_uses_20250919",
            "trigger": {"type": "input_tokens", "value": CLEAR_TRIGGER},
            "keep": {"type": "tool_uses", "value": CLEAR_KEEP},
            "clear_at_least": {"type": "input_tokens", "value": CLEAR_AT_LEAST},
        }]});
    }
    body
}

fn message_json(message: &Message) -> Value {
    let content: Vec<Value> = message.content.iter().filter_map(block_json).collect();
    json!({
        "role": match message.role {
            Role::User => "user",
            Role::Assistant => "assistant",
        },
        "content": content,
    })
}

fn block_json(block: &Block) -> Option<Value> {
    Some(match block {
        // The API refuses an empty text block.
        Block::Text(text) if text.is_empty() => return None,
        Block::Text(text) => json!({"type": "text", "text": text}),
        Block::ToolUse { id, name, input } => {
            json!({"type": "tool_use", "id": id, "name": name, "input": input})
        }
        Block::ToolResult {
            tool_use_id,
            content,
            is_error,
        } => {
            let mut parts: Vec<Value> = content
                .iter()
                .filter_map(|part| match part {
                    ResultPart::Text(t) if t.is_empty() => None,
                    ResultPart::Text(t) => Some(json!({"type": "text", "text": t})),
                    ResultPart::Image { media_type, data } => Some(json!({
                        "type": "image",
                        "source": {"type": "base64", "media_type": media_type, "data": data},
                    })),
                })
                .collect();
            if parts.is_empty() {
                parts.push(json!({"type": "text", "text": "(no answer)"}));
            }
            let mut result = json!({
                "type": "tool_result",
                "tool_use_id": tool_use_id,
                "content": parts,
            });
            if *is_error {
                result["is_error"] = json!(true);
            }
            result
        }
        Block::Opaque(raw) => raw.clone(),
    })
}

/// Reads the answer of `POST /v1/messages`.
///
/// It reads a successful answer only, one that was charged: when a part the
/// API always sends is missing, what it cost is unknown, and the error says
/// the call may have been charged ([`ErrorKind::Interrupted`]).
pub fn parse_reply(body: &Value) -> Result<Reply, ProviderError> {
    let bad = |what: &str| ProviderError {
        kind: ErrorKind::Interrupted,
        message: format!(
            "answer without {what}; the call may have been charged: {}",
            short(body)
        ),
    };
    let content = body
        .get("content")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("content"))?
        .iter()
        .map(|block| match block.get("type").and_then(Value::as_str) {
            Some("text") => Block::Text(
                block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            ),
            Some("tool_use") => Block::ToolUse {
                id: str_of(block, "id"),
                name: str_of(block, "name"),
                input: block.get("input").cloned().unwrap_or_else(|| json!({})),
            },
            // Thinking, tool search, whatever comes: it goes back as it came.
            _ => Block::Opaque(block.clone()),
        })
        .collect();
    let stop = match body.get("stop_reason").and_then(Value::as_str) {
        Some("end_turn" | "stop_sequence") => Stop::EndTurn,
        Some("tool_use") => Stop::ToolUse,
        Some("max_tokens") => Stop::MaxTokens,
        Some("refusal") => Stop::Refusal,
        Some("pause_turn") => Stop::PauseTurn,
        Some(other) => Stop::Other(other.to_owned()),
        None => return Err(bad("stop_reason")),
    };
    let usage = body
        .get("usage")
        .filter(|u| u.is_object())
        .ok_or_else(|| bad("usage"))?;
    let required = |field: &str| {
        usage
            .get(field)
            .and_then(Value::as_u64)
            .ok_or_else(|| bad(&format!("usage.{field}")))
    };
    let (input, output) = (required("input_tokens")?, required("output_tokens")?);
    // The cache counts are optional: absent or null, nothing was cached.
    let count = |field: &str| usage.get(field).and_then(Value::as_u64).unwrap_or(0);
    Ok(Reply {
        id: str_of(body, "id"),
        model: str_of(body, "model"),
        content,
        stop,
        usage: Usage {
            input,
            cache_read: count("cache_read_input_tokens"),
            cache_write: count("cache_creation_input_tokens"),
            output,
        },
        usage_known: true,
    })
}

fn str_of(v: &Value, field: &str) -> String {
    v.get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The start of an answer, for error messages.
fn short(body: &Value) -> String {
    let text = body.to_string();
    match text.char_indices().nth(300) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text,
    }
}

/// The error the API described, by HTTP status.
pub fn error_from(status: u16, body: &str) -> ProviderError {
    let said = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| {
            let e = v.get("error")?;
            Some(format!(
                "{}: {}",
                e.get("type").and_then(Value::as_str).unwrap_or("error"),
                e.get("message").and_then(Value::as_str).unwrap_or_default()
            ))
        })
        .unwrap_or_else(|| body.chars().take(300).collect());
    let kind = match status {
        401 | 403 => ErrorKind::Auth,
        429 | 500..=599 => ErrorKind::Busy,
        _ => ErrorKind::BadRequest,
    };
    ProviderError {
        kind,
        message: format!("HTTP {status}: {said}"),
    }
}

/// How the agent talks to Anthropic: the address, the key and, in a browser,
/// the header that allows the direct call (decision A5). The key is never
/// printed: `Debug` shows only the address.
#[derive(Clone)]
pub struct Anthropic {
    key: Secret,
    base_url: String,
    /// A call made from inside a web page (`fetch`).
    browser: bool,
}

/// How the request authenticates.
#[derive(Clone)]
enum Secret {
    /// The person's own key, in `x-api-key`.
    ApiKey(String),
    /// The account's session on the project's service (credits), in
    /// `Authorization: Bearer`.
    Session(String),
}

impl std::fmt::Debug for Anthropic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Anthropic")
            .field("base_url", &self.base_url)
            .field("browser", &self.browser)
            .finish_non_exhaustive()
    }
}

impl Anthropic {
    /// With the person's own key (BYOK). Without `base_url`, the official API.
    pub fn new(key: impl Into<String>, base_url: Option<String>) -> Self {
        Self {
            key: Secret::ApiKey(key.into().trim().to_owned()),
            base_url: base_url
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned())
                .trim_end_matches('/')
                .to_owned(),
            browser: false,
        }
    }

    /// The same format, through the project's service (credits,
    /// `NewEraHosted`): the account's session instead of a key, and the
    /// proxy's address.
    pub fn hosted(session: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            key: Secret::Session(session.into()),
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            browser: false,
        }
    }

    /// For calls from inside a web page: Anthropic requires the
    /// `anthropic-dangerous-direct-browser-access` header.
    #[must_use]
    pub fn from_browser(mut self) -> Self {
        self.browser = true;
        self
    }

    /// The key from `ANTHROPIC_API_KEY` and, if set, the address from
    /// `ANTHROPIC_BASE_URL`. With `NEWERA_HOSTED_TOKEN` (an access token of
    /// the account, from the editor's sign-in), the project's credits instead
    /// of a key: the hosted service, or `ANTHROPIC_BASE_URL` when set.
    pub fn from_env() -> Result<Self, String> {
        let base = std::env::var("ANTHROPIC_BASE_URL")
            .ok()
            .filter(|u| !u.trim().is_empty());
        if let Some(token) = std::env::var("NEWERA_HOSTED_TOKEN")
            .ok()
            .filter(|t| !t.trim().is_empty())
        {
            return Ok(Self::hosted(
                token.trim(),
                base.unwrap_or_else(|| HOSTED_BASE_URL.to_owned()),
            ));
        }
        let key = std::env::var("ANTHROPIC_API_KEY")
            .ok()
            .filter(|k| !k.trim().is_empty())
            .ok_or(
                "ANTHROPIC_API_KEY is not set. Create a key in the Anthropic Console \
                 (preferably in a workspace with a spending limit) and export it; \
                 .env.example shows the variable's name.",
            )?;
        Ok(Self::new(key, base))
    }
}

impl Wire for Anthropic {
    fn name(&self) -> &'static str {
        match self.key {
            Secret::ApiKey(_) => "anthropic",
            Secret::Session(_) => "newera-hosted",
        }
    }

    fn build(&self, turn: &Turn<'_>) -> HttpRequest {
        let mut headers = vec![
            ("content-type".to_owned(), "application/json".to_owned()),
            ("anthropic-version".to_owned(), API_VERSION.to_owned()),
        ];
        match &self.key {
            Secret::ApiKey(key) => headers.push(("x-api-key".to_owned(), key.clone())),
            Secret::Session(token) => {
                headers.push(("authorization".to_owned(), format!("Bearer {token}")));
            }
        }
        if self.browser {
            headers.push((
                "anthropic-dangerous-direct-browser-access".to_owned(),
                "true".to_owned(),
            ));
        }
        if turn.clear_tool_results {
            headers.push(("anthropic-beta".to_owned(), CONTEXT_BETA.to_owned()));
        }
        HttpRequest {
            url: format!("{}/v1/messages", self.base_url),
            headers,
            body: request_body(turn).to_string(),
        }
    }

    fn read(&self, status: u16, body: &str) -> Result<Reply, ProviderError> {
        if status != 200 {
            return Err(error_from(status, body));
        }
        // A 200 was charged: an answer that cannot be read still cost.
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
    use crate::provider::{Effort, ToolSpec};

    fn tools() -> Vec<ToolSpec> {
        ["home", "create", "layout"]
            .iter()
            .map(|name| ToolSpec {
                name: (*name).to_owned(),
                description: format!("does {name}"),
                input_schema: json!({"type": "object", "properties": {}}),
            })
            .collect()
    }

    fn body(loading: &ToolLoading, messages: &[Message]) -> Value {
        let tools = tools();
        request_body(&Turn {
            model: "claude-haiku-5-5",
            effort: Effort::Low,
            max_tokens: 1000,
            system: "system",
            tools: &tools,
            loading,
            messages,
            clear_tool_results: false,
        })
    }

    /// The body follows the documented format: effort in `output_config`, no
    /// `temperature` and no thinking budget, cache on the system prompt, on the
    /// last tool and at the top.
    #[test]
    fn the_body_follows_the_documented_shape() {
        let b = body(&ToolLoading::All, &[Message::user("a bedroom")]);
        assert_eq!(b["model"], "claude-haiku-5-5");
        assert_eq!(b["max_tokens"], 1000);
        assert_eq!(b["output_config"]["effort"], "low");
        assert!(b.get("temperature").is_none());
        assert!(b.get("thinking").is_none());
        assert_eq!(b["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(b["cache_control"]["type"], "ephemeral");
        let tools = b["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[2]["name"], "layout");
        assert_eq!(tools[2]["cache_control"]["type"], "ephemeral");
        assert!(tools[0].get("cache_control").is_none());
        assert_eq!(b["messages"][0]["role"], "user");
        assert_eq!(b["messages"][0]["content"][0]["text"], "a bedroom");
    }

    /// Two calls of the same session start with the same bytes: without that
    /// the cache never hits.
    #[test]
    fn the_prefix_is_the_same_on_every_call() {
        let first = body(&ToolLoading::All, &[Message::user("a")]);
        let second = body(
            &ToolLoading::All,
            &[
                Message::user("a"),
                Message {
                    role: Role::Assistant,
                    content: vec![Block::Text("b".into())],
                },
            ],
        );
        assert_eq!(first["tools"].to_string(), second["tools"].to_string());
        assert_eq!(first["system"].to_string(), second["system"].to_string());
    }

    /// With the search: the search tool first, `defer_loading` on the tools
    /// not loaded, and the cache on the last loaded one (a deferred tool with
    /// cache gets a 400).
    #[test]
    fn deferred_tools_keep_the_cache_on_a_loaded_one() {
        let loading = ToolLoading::Deferred {
            always: vec!["home".to_owned()],
        };
        let b = body(&loading, &[Message::user("x")]);
        let tools = b["tools"].as_array().unwrap();
        assert_eq!(tools[0]["type"], "tool_search_tool_bm25_20251119");
        assert!(tools[0].get("defer_loading").is_none());
        assert_eq!(tools[1]["name"], "home");
        assert!(tools[1].get("defer_loading").is_none());
        assert_eq!(tools[1]["cache_control"]["type"], "ephemeral");
        for t in &tools[2..] {
            assert_eq!(t["defer_loading"], true, "{t}");
            assert!(t.get("cache_control").is_none(), "{t}");
        }
    }

    /// Tool results: text, a base64 image and the error flag.
    #[test]
    fn tool_results_carry_text_images_and_errors() {
        let m = Message {
            role: Role::User,
            content: vec![
                Block::ToolResult {
                    tool_use_id: "toolu_1".into(),
                    content: vec![
                        ResultPart::Text("ok rev=2".into()),
                        ResultPart::Image {
                            media_type: "image/png".into(),
                            data: "AAAA".into(),
                        },
                    ],
                    is_error: false,
                },
                Block::ToolResult {
                    tool_use_id: "toolu_2".into(),
                    content: vec![],
                    is_error: true,
                },
            ],
        };
        let b = body(&ToolLoading::All, &[m]);
        let c = &b["messages"][0]["content"];
        assert_eq!(c[0]["type"], "tool_result");
        assert_eq!(c[0]["content"][1]["source"]["media_type"], "image/png");
        assert!(c[0].get("is_error").is_none());
        assert_eq!(c[1]["is_error"], true);
        assert_eq!(
            c[1]["content"][0]["type"], "text",
            "empty content becomes text"
        );
    }

    /// An answer with thinking, a server-side search and a tool call: what the
    /// agent does not understand goes back as it came.
    #[test]
    fn a_reply_reads_and_keeps_what_it_does_not_understand() {
        let raw = json!({
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "claude-sonnet-5-5",
            "content": [
                {"type": "thinking", "thinking": "", "signature": "sig"},
                {"type": "text", "text": "I will draw it."},
                {"type": "server_tool_use", "id": "srvtoolu_1", "name": "tool_search_tool_bm25", "input": {"query": "walls"}},
                {"type": "tool_search_tool_result", "tool_use_id": "srvtoolu_1", "content": {"type": "tool_search_tool_search_result", "tool_references": [{"type": "tool_reference", "tool_name": "create"}]}},
                {"type": "tool_use", "id": "toolu_1", "name": "create", "input": {"walls": []}}
            ],
            "stop_reason": "tool_use",
            "usage": {"input_tokens": 10, "cache_read_input_tokens": 20000, "cache_creation_input_tokens": 300, "output_tokens": 50}
        });
        let reply = parse_reply(&raw).unwrap();
        assert_eq!(reply.stop, Stop::ToolUse);
        assert_eq!(reply.model, "claude-sonnet-5-5");
        assert_eq!(
            reply.usage,
            Usage {
                input: 10,
                cache_read: 20000,
                cache_write: 300,
                output: 50
            }
        );
        assert_eq!(reply.text(), "I will draw it.");
        assert_eq!(reply.tool_uses().count(), 1);
        // Sent back on the next call, the answer is the same, block by block.
        let echoed = message_json(&Message {
            role: Role::Assistant,
            content: reply.content.clone(),
        });
        assert_eq!(echoed["content"], raw["content"]);
    }

    #[test]
    fn refusals_and_limits_are_read() {
        for (said, stop) in [
            ("refusal", Stop::Refusal),
            ("max_tokens", Stop::MaxTokens),
            ("pause_turn", Stop::PauseTurn),
            ("end_turn", Stop::EndTurn),
        ] {
            let raw = json!({"id": "m", "model": "x", "content": [], "stop_reason": said,
                             "usage": {"input_tokens": 1, "output_tokens": 0}});
            assert_eq!(parse_reply(&raw).unwrap().stop, stop);
        }
    }

    /// A successful answer was charged: without the counts it was charged for,
    /// what it cost is unknown, and the error says it may have cost. The cache
    /// counts are optional.
    #[test]
    fn an_answer_without_its_counts_may_have_cost() {
        for usage in [
            json!(null),
            json!({"input_tokens": 10}),
            json!({"output_tokens": 10}),
            json!({"input_tokens": null, "output_tokens": 3}),
        ] {
            let raw = json!({"id": "m", "model": "x", "content": [], "stop_reason": "end_turn", "usage": usage});
            let error = parse_reply(&raw).unwrap_err();
            assert_eq!(error.kind, ErrorKind::Interrupted, "{usage}");
        }
        let raw = json!({"id": "m", "model": "x", "content": [], "stop_reason": "end_turn",
                         "usage": {"input_tokens": 10, "output_tokens": 3, "cache_read_input_tokens": null}});
        assert_eq!(parse_reply(&raw).unwrap().usage.cache_read, 0);
        let wire = Anthropic::new("k", None);
        assert_eq!(
            wire.read(200, "{not json").unwrap_err().kind,
            ErrorKind::Interrupted
        );
    }

    /// With old tool results to clear, the body asks for context editing
    /// with its thresholds and the request carries the beta; without, neither.
    #[test]
    fn clearing_old_tool_results_asks_for_context_editing() {
        let tools = tools();
        let messages = [Message::user("hi")];
        let turn = |clear| Turn {
            model: "claude-haiku-5-5",
            effort: Effort::Medium,
            max_tokens: 100,
            system: "s",
            tools: &tools,
            loading: &ToolLoading::All,
            messages: &messages,
            clear_tool_results: clear,
        };
        let wire = Anthropic::new("k", None);
        let on = wire.build(&turn(true));
        let body: Value = serde_json::from_str(&on.body).unwrap();
        let edit = &body["context_management"]["edits"][0];
        assert_eq!(edit["type"], "clear_tool_uses_20250919");
        assert_eq!(edit["trigger"]["value"], CLEAR_TRIGGER);
        assert_eq!(
            edit["keep"],
            json!({"type": "tool_uses", "value": CLEAR_KEEP})
        );
        assert!(
            on.headers
                .iter()
                .any(|(k, v)| k == "anthropic-beta" && v == CONTEXT_BETA)
        );
        let off = wire.build(&turn(false));
        assert!(!off.body.contains("context_management"));
        assert!(!off.headers.iter().any(|(k, _)| k == "anthropic-beta"));
    }

    /// Through the project's service: the account's session instead of a key,
    /// never `x-api-key`, and the proxy's address.
    #[test]
    fn the_hosted_provider_sends_the_account_not_a_key() {
        let tools = tools();
        let turn = Turn {
            model: "claude-haiku-5-5",
            effort: Effort::Low,
            max_tokens: 100,
            system: "s",
            tools: &tools,
            loading: &ToolLoading::All,
            messages: &[],
            clear_tool_results: false,
        };
        let hosted = Anthropic::hosted("tok", HOSTED_BASE_URL);
        assert_eq!(hosted.name(), "newera-hosted");
        let request = hosted.build(&turn);
        assert_eq!(request.url, "https://mcp.3dneweraai.com/ai/v1/messages");
        assert!(request.headers.iter().all(|(h, _)| h != "x-api-key"));
        assert!(
            request
                .headers
                .contains(&("authorization".to_owned(), "Bearer tok".to_owned()))
        );
        let byok = Anthropic::new("sk-x", None).from_browser().build(&turn);
        assert!(byok.headers.contains(&(
            "anthropic-dangerous-direct-browser-access".to_owned(),
            "true".to_owned()
        )));
        assert!(!format!("{:?}", Anthropic::new("sk-secret", None)).contains("secret"));
    }

    #[test]
    fn errors_say_what_the_api_said() {
        let e = error_from(
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
        );
        assert_eq!(e.kind, ErrorKind::Auth);
        assert!(e.message.contains("invalid x-api-key"), "{}", e.message);
        assert_eq!(error_from(529, "overloaded").kind, ErrorKind::Busy);
        assert_eq!(error_from(400, "{}").kind, ErrorKind::BadRequest);
        assert!(
            crate::provider::retryable(529)
                && crate::provider::retryable(429)
                && !crate::provider::retryable(400)
        );
    }
}
