//! The fixed MCP address, `/mcp`: the same for everyone, and each AI client
//! acts for the account its token belongs to.
//!
//! A call goes to that account's tab — the editor at 3dneweraai.com/app,
//! signed in — through the relay. The handshake, the tool list and the
//! pages are answered here, so a client can connect before the tab is open.

use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

use crate::{AppState, oauth};

/// Protocol versions this endpoint speaks, newest first.
const VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

/// The 401 that sends a client to the metadata, and from there to sign-in.
fn unauthorized(app: &AppState) -> Response {
    let mut response = (
        StatusCode::UNAUTHORIZED,
        Json(
            json!({"error": "invalid_token", "error_description": "sign in to use 3D New Era AI"}),
        ),
    )
        .into_response();
    let challenge = format!(
        r#"Bearer resource_metadata="{}/.well-known/oauth-protected-resource/mcp", scope="{}""#,
        app.config.public_url,
        oauth::SCOPE
    );
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_str(&challenge).expect("ASCII"),
    );
    response
}

/// `POST /mcp`: one JSON-RPC message, or a batch.
pub async fn post(State(app): State<AppState>, headers: HeaderMap, body: String) -> Response {
    let Some((account, client)) = oauth::caller(&app, &headers).await else {
        return unauthorized(&app);
    };
    if !app.limits.allow(
        &format!("mcp:{}", account.id),
        2400,
        Duration::from_secs(3600),
    ) {
        return (StatusCode::TOO_MANY_REQUESTS, "too many calls this hour").into_response();
    }
    let Ok(parsed) = serde_json::from_str::<Value>(&body) else {
        return Json(
            json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "not JSON"}}),
        )
        .into_response();
    };
    match parsed {
        Value::Array(batch) => {
            let mut answers = Vec::new();
            for message in &batch {
                count(&app, &client, message).await;
                if let Some(answer) = answer(&app, &account, message).await {
                    answers.push(answer);
                }
            }
            if answers.is_empty() {
                StatusCode::ACCEPTED.into_response()
            } else {
                Json(Value::Array(answers)).into_response()
            }
        }
        message => {
            count(&app, &client, &message).await;
            match answer(&app, &account, &message).await {
                Some(answer) => Json(answer).into_response(),
                None => StatusCode::ACCEPTED.into_response(),
            }
        }
    }
}

/// What a message counts as in `mcp_usage`, if anything: the handshake (and
/// the client it names), the tool list, and each tool called. Notifications,
/// pings and pages are not counted. A tool the service does not have counts
/// as `call:unknown`, so a client cannot fill the table with names.
fn events(message: &Value, known: impl Fn(&str) -> bool) -> Vec<String> {
    if message.get("id").is_none() {
        return Vec::new();
    }
    let params = message.get("params");
    match message.get("method").and_then(Value::as_str) {
        Some("initialize") => {
            let info = params.and_then(|p| p.get("clientInfo"));
            let said = |key: &str| {
                info.and_then(|i| i.get(key))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
            };
            let name = format!("{} {}", said("name"), said("version"));
            vec!["initialize".to_owned(), format!("client:{}", label(&name))]
        }
        Some("tools/list") => vec!["tools/list".to_owned()],
        Some("tools/call") => {
            let name = params
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            let name = if known(name) { name } else { "unknown" };
            vec![format!("call:{name}")]
        }
        _ => Vec::new(),
    }
}

/// A name a client gave, fit to be counted under: letters, digits and a few
/// marks, at most 48 of them. Nothing left: `unnamed`.
fn label(text: &str) -> String {
    let kept: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || " ._-/:@()".contains(*c))
        .take(48)
        .collect();
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    if kept.is_empty() {
        "unnamed".to_owned()
    } else {
        kept
    }
}

/// Whether the service has a tool by this name: the editor's, its own, or a
/// remote renderer's.
fn known_tool(app: &AppState, name: &str) -> bool {
    static EDITOR: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let editor = EDITOR.get_or_init(|| {
        newera_mcp::tools()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect()
    });
    editor.iter().any(|t| t == name)
        || newera_mcp::surface::HOSTED_ONLY.contains(&name)
        || app.engine.remote_only(name)
}

/// Counts the message in `mcp_usage`. A count that fails is logged and the
/// call goes on: the numbers are for us, the call is for the person.
async fn count(app: &AppState, client: &str, message: &Value) {
    let client = label(client);
    for event in events(message, |name| known_tool(app, name)) {
        let counted = sqlx::query(
            "insert into mcp_usage (day, client, event, calls) values (current_date, $1, $2, 1)
             on conflict (day, client, event) do update set calls = mcp_usage.calls + 1",
        )
        .bind(&client)
        .bind(&event)
        .execute(&app.db)
        .await;
        if let Err(err) = counted {
            tracing::warn!("mcp_usage: {err}");
        }
    }
}

/// No server-to-client stream here; clients carry on over POST.
pub async fn get() -> StatusCode {
    StatusCode::METHOD_NOT_ALLOWED
}

fn result(id: &Value, result: Value) -> Value {
    let mut answer = json!({"jsonrpc": "2.0", "id": id});
    answer["result"] = result;
    answer
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The tools a client sees: the editor's, minus what is only for a desktop,
/// with the file tools saying what they do here, and the projects list.
fn hosted_tools(remote: Vec<Value>) -> Vec<Value> {
    // What the service offers and how it words it is the MCP crate's to say.
    let mut tools = newera_mcp::surface::tools(newera_mcp::Transport::Cloud);
    // Renders done elsewhere, when a renderer there is on.
    tools.extend(remote);
    tools.push(json!({
        "name": newera_mcp::surface::HOSTED_ONLY[0],
        "title": "List your projects",
        "description": "The projects kept in the account: rows [name, id, kb, updated, active], the space used and the plan's limits. file action=open switches the active one; action=new starts one.",
        "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false},
        "annotations": {"title": "List your projects", "readOnlyHint": true, "openWorldHint": false},
        "outputSchema": {
            "type": "object",
            "properties": {
                "rows": {"type": "array", "description": "[name, id, kb, updated (unix seconds), active]"},
                "columns": {"type": "array", "items": {"type": "string"}, "description": "What each row holds"},
                "used_kb": {"type": "integer", "description": "Space the projects take, kB"},
                "limits": {"type": "object", "description": "What the account's plan allows"},
            },
            "required": ["rows", "columns", "used_kb", "limits"],
        },
    }));
    tools.push(json!({
        "name": newera_mcp::surface::HOSTED_ONLY[1],
        "title": "Render status",
        "description": "How a render or an export that outlived its call stands: a call that takes longer than about 45 s answers a job id instead of waiting; this gives that job's result once it ends (the image or the link), says it is still running, or with cancel=true stops it and lets the account render again. Without job, says whether one is running.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "job": {"type": "string", "description": "The job id the render answered"},
                "cancel": {"type": "boolean", "description": "Stop the job and free the account for another render"},
            },
            "additionalProperties": false,
        },
        "annotations": {"title": "Render status", "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false},
    }));
    // Every tool here works on the account: say so per tool, the way the
    // OpenAI Apps SDK reads it, so ChatGPT signs the person in first.
    for tool in &mut tools {
        tool["securitySchemes"] = json!([{"type": "oauth2", "scopes": [oauth::SCOPE]}]);
    }
    tools
}

async fn answer(
    app: &AppState,
    account: &crate::accounts::Account,
    message: &Value,
) -> Option<Value> {
    let id = message.get("id").cloned().unwrap_or(Value::Null);
    let notification = message.get("id").is_none();
    let method = message.get("method").and_then(Value::as_str).unwrap_or("");
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    match method {
        "initialize" => {
            let asked = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("");
            let version = VERSIONS
                .iter()
                .find(|v| **v == asked)
                .unwrap_or(&VERSIONS[1]);
            Some(result(
                &id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {}, "resources": {}, "prompts": {}},
                    "serverInfo": {
                        "name": "3d-new-era-ai",
                        "title": "3D New Era AI",
                        "version": env!("CARGO_PKG_VERSION"),
                        "description": newera_mcp::output::DESCRIPTION,
                        "websiteUrl": newera_mcp::output::WEBSITE,
                        "icons": newera_mcp::output::icons(),
                    },
                    "instructions": newera_mcp::surface::instructions(newera_mcp::Transport::Cloud),
                }),
            ))
        }
        _ if notification => None,
        "ping" => Some(result(&id, json!({}))),
        "tools/list" => Some(result(
            &id,
            json!({ "tools": hosted_tools(app.engine.remote_tools()) }),
        )),
        "prompts/list" | "prompts/get" => Some(prompt_answer(&id, method, &params)),
        "resources/list" => Some(result(&id, newera_mcp::app::resource_list())),
        "resources/read" => {
            let uri = params
                .get("uri")
                .and_then(Value::as_str)
                .unwrap_or_default();
            Some(match newera_mcp::app::read(uri) {
                Some(found) => result(&id, found),
                None => failure(&id, -32002, &format!("no resource {uri}")),
            })
        }
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let own =
                newera_mcp::surface::HOSTED_ONLY.contains(&name) || app.engine.remote_only(name);
            if !own && !newera_mcp::Transport::Cloud.offers(name) {
                return Some(result(
                    &id,
                    json!({"content": [{"type": "text", "text": format!("{name} runs only in the desktop app")}], "isError": true}),
                ));
            }
            // The person's own editor, when it is open and signed in; the
            // cloud project otherwise. `projects` and `render_status` are
            // always the cloud's.
            if !own && let Some(room) = app.rooms.owned_by(&account.id) {
                // The tab may run an editor older than this service: its
                // answer gets its fields here, as the engine's do.
                let mut answer = newera_relay::answer_in(&app.rooms, &room, message).await;
                if let Some(result) = answer.as_mut().and_then(|a| a.get_mut("result")) {
                    newera_mcp::output::structure_json(result);
                }
                return answer;
            }
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let plan = match crate::accounts::plan_of(&app.db, &account.id).await {
                Ok(plan) => plan,
                Err(err) => {
                    tracing::error!("plan: {err}");
                    return Some(failure(
                        &id,
                        -32603,
                        "the service could not read the account's plan",
                    ));
                }
            };
            match app
                .engine
                .call(
                    &app.db,
                    &app.config.public_url,
                    &app.config.editor_url,
                    &account.id,
                    &plan,
                    name,
                    args,
                )
                .await
            {
                Ok(mut answer) => {
                    newera_mcp::output::structure_json(&mut answer);
                    Some(result(&id, answer))
                }
                Err(err) => {
                    tracing::error!("engine {name}: {err:#}");
                    Some(result(
                        &id,
                        json!({"content": [{"type": "text", "text": format!("{name} failed on the server: {err}")}], "isError": true}),
                    ))
                }
            }
        }
        other => Some(failure(
            &id,
            -32601,
            &format!("this server does not do {other}"),
        )),
    }
}

/// The plugin's skills, as prompts: the same for every account.
fn prompt_answer(id: &Value, method: &str, params: &Value) -> Value {
    if method == "prompts/list" {
        return result(id, newera_mcp::prompts::list());
    }
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match newera_mcp::prompts::get(name, params.get("arguments").and_then(Value::as_object)) {
        Some(found) => result(id, found),
        None => failure(
            id,
            -32602,
            &format!("no prompt {name}; prompts/list names the ones there are"),
        ),
    }
}

#[cfg(test)]
mod tests {
    /// The skills reach a client that adds the service as a connector, with
    /// no plugin: listed as prompts, and each one fetched by its name.
    #[test]
    fn the_skills_are_prompts() {
        let id = json!(7);
        let listed = prompt_answer(&id, "prompts/list", &Value::Null);
        let names: Vec<&str> = listed["result"]["prompts"]
            .as_array()
            .expect("prompts")
            .iter()
            .filter_map(|p| p["name"].as_str())
            .collect();
        assert!(names.contains(&"design-a-home"), "{names:?}");
        let got = prompt_answer(
            &id,
            "prompts/get",
            &json!({"name": "trace-a-floor-plan", "arguments": {"request": "planta.pdf"}}),
        );
        let text = got["result"]["messages"][0]["content"]["text"]
            .as_str()
            .expect("text");
        assert!(text.contains("edit_background") && text.ends_with("planta.pdf"));
        let missing = prompt_answer(&id, "prompts/get", &json!({"name": "nothing"}));
        assert_eq!(missing["error"]["code"], -32602);
    }

    use super::*;

    /// The instructions name every tool the service lists, its own
    /// `projects` included: a client that defers definitions shows the model
    /// only the names and these words.
    #[test]
    fn the_instructions_name_every_hosted_tool() {
        let said = newera_mcp::surface::instructions(newera_mcp::Transport::Cloud);
        for tool in hosted_tools(Vec::new()) {
            let name = tool["name"].as_str().unwrap();
            assert!(
                said.contains(&format!(" {name}")),
                "the instructions leave out {name}"
            );
        }
    }

    /// The handshake counts with the client it names; a call with its tool,
    /// or as `unknown` when there is no such tool; notifications not at all.
    #[test]
    fn what_a_message_counts_as() {
        let known = |name: &str| name == "create";
        let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"clientInfo": {"name": "Cursor", "version": "2.1.0"}}});
        assert_eq!(events(&hello, known), ["initialize", "client:Cursor 2.1.0"]);
        let bare = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}});
        assert_eq!(events(&bare, known), ["initialize", "client:unnamed"]);
        let list = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"});
        assert_eq!(events(&list, known), ["tools/list"]);
        let call = json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "create"}});
        assert_eq!(events(&call, known), ["call:create"]);
        let made_up = json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "x'; drop"}});
        assert_eq!(events(&made_up, known), ["call:unknown"]);
        let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        assert!(events(&note, known).is_empty());
        let ping = json!({"jsonrpc": "2.0", "id": 5, "method": "ping"});
        assert!(events(&ping, known).is_empty());
    }

    /// A client's name is kept short and plain, whatever it sends.
    #[test]
    fn a_client_name_is_kept_short_and_plain() {
        assert_eq!(label("ChatGPT"), "ChatGPT");
        assert_eq!(label("  claude-code   2.0.14 "), "claude-code 2.0.14");
        assert_eq!(label("<script>\u{0}é"), "script");
        assert_eq!(label(""), "unnamed");
        assert_eq!(label(&"a".repeat(500)).len(), 48);
    }

    /// No hosted tool works without the account, and each one says so.
    #[test]
    fn every_hosted_tool_asks_for_the_account() {
        let tools = hosted_tools(vec![json!({"name": "render_video"})]);
        assert!(tools.iter().any(|t| t["name"] == "projects"));
        assert!(
            tools.iter().any(|t| t["name"] == "render_video"),
            "a remote renderer's tools are listed"
        );
        for tool in &tools {
            assert_eq!(
                tool["securitySchemes"],
                json!([{"type": "oauth2", "scopes": ["newera"]}]),
                "{}",
                tool["name"]
            );
        }
    }
}
