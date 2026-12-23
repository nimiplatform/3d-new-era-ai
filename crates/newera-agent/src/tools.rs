//! The agent's tools: the MCP server's own, called in process (A2).
//!
//! The list comes from [`newera_mcp::tools`], in the order the server declares
//! it, and every call goes through [`newera_mcp::call`] on the open document.
//! A new MCP tool shows up here with no work. Left out are only the ones that
//! need the person's machine (video files, plugins, the `feedback` note): the
//! agent offers what the editor offers in a browser, so the desktop and the
//! web get the same assistant.

use newera_core::SharedDocument;
use newera_mcp::Transport;
use serde_json::Value;

use crate::ResultPart;
use crate::provider::ToolSpec;

/// The set of tools the agent offers: the browser editor's.
pub const SURFACE: Transport = Transport::Browser;

/// Tools the agent does not offer although the editor does: the ones that
/// write to disk at any path (saving the project, exporting). Saving and
/// exporting are up to the person, in the editor; the agent works on the open
/// project and touches no other file.
pub const NOT_FOR_THE_AGENT: [&str; 2] = ["file", "export"];

/// Whether the agent offers the tool.
pub fn offered(name: &str) -> bool {
    SURFACE.offers(name) && !NOT_FOR_THE_AGENT.contains(&name)
}

/// Tools that stay loaded even with the tool search on: the ones almost every
/// session uses, so the model does not have to search for the obvious.
pub const ALWAYS_LOADED: [&str; 4] = ["home", "create", "place", "layout"];

/// The tools, in the stable order they go to the model in.
pub fn specs() -> Vec<ToolSpec> {
    newera_mcp::tools()
        .into_iter()
        .filter(|t| offered(&t.name))
        .map(|t| {
            let value = serde_json::to_value(&t).unwrap_or(Value::Null);
            ToolSpec {
                name: t.name.to_string(),
                description: value
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                input_schema: value
                    .get("inputSchema")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({"type": "object"})),
            }
        })
        .collect()
}

/// What a tool answered, already in the conversation's format.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub content: Vec<ResultPart>,
    pub is_error: bool,
}

impl Outcome {
    /// The answer's text, for progress and reports.
    pub fn text(&self) -> String {
        self.content
            .iter()
            .map(|p| match p {
                ResultPart::Text(t) => t.as_str(),
                ResultPart::Image { .. } => "[image]",
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Runs a tool on the document. An unknown name or an argument that does not
/// fit comes back as an error with the reason, which is what the model needs
/// to fix its own call.
pub fn run(document: &SharedDocument, name: &str, input: Value) -> Outcome {
    let refused = if offered(name) {
        outside_the_project(document, name, &input)
    } else {
        Some(format!("{name} is not available to the assistant"))
    };
    if let Some(why) = refused {
        return Outcome {
            content: vec![ResultPart::Text(why)],
            is_error: true,
        };
    }
    match newera_mcp::call(document.clone(), name, input) {
        Err(why) => Outcome {
            content: vec![ResultPart::Text(why)],
            is_error: true,
        },
        Ok(result) => from_result(&serde_json::to_value(&result).unwrap_or(Value::Null)),
    }
}

/// Why a call would reach a file the open project does not hold, if it would.
///
/// The tools run natively, so a file named in a call is opened from the disk:
/// `model file=` and `edit_model file=` load a 3D model, an `img:` finish an
/// image the renders then show the model, and `cut_list path=` writes. The
/// assistant works on the open project, so it may name only files the project
/// already uses (inspecting a piece's model stays possible) and writes none.
fn outside_the_project(document: &SharedDocument, name: &str, input: &Value) -> Option<String> {
    if name == "cut_list" && input.get("path").is_some() {
        return Some(
            "the assistant writes no files: give the cut list in the answer, and the person \
             exports it from the editor"
                .to_owned(),
        );
    }
    let mut named = Vec::new();
    files_named(input, &mut named);
    if named.is_empty() {
        return None;
    }
    let held = serde_json::to_string(document.read().home()).unwrap_or_default();
    let outside: Vec<String> = named
        .into_iter()
        .filter(|file| {
            let escaped = serde_json::to_string(file).unwrap_or_default();
            !held.contains(escaped.trim_matches('"'))
        })
        .collect();
    (!outside.is_empty()).then(|| {
        format!(
            "the assistant opens only files the project already uses, and {} is not one: \
             use catalog pieces, finishes without img:, or ask the person to import the file",
            outside.join(", ")
        )
    })
}

/// The files on disk a call names: what `file` and `path` say, and the image
/// of an `img:` finish.
fn files_named(input: &Value, out: &mut Vec<String>) {
    match input {
        Value::Object(fields) => {
            for (key, value) in fields {
                match (key.as_str(), value) {
                    ("file" | "path", Value::String(file)) => out.push(file.clone()),
                    _ => files_named(value, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|v| files_named(v, out)),
        Value::String(text) if text.contains("img:") => {
            let image = text
                .parse::<newera_core::Material>()
                .ok()
                .and_then(|m| m.image);
            out.push(image.unwrap_or_else(|| text.clone()));
        }
        _ => {}
    }
}

/// Reads an MCP `CallToolResult` already in JSON: text and images, and whether
/// it is an error.
pub fn from_result(result: &Value) -> Outcome {
    let content = result
        .get("content")
        .and_then(Value::as_array)
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|b| match b.get("type").and_then(Value::as_str) {
                    Some("text") => Some(ResultPart::Text(
                        b.get("text")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                    )),
                    Some("image") => Some(ResultPart::Image {
                        media_type: b
                            .get("mimeType")
                            .and_then(Value::as_str)
                            .unwrap_or("image/png")
                            .to_owned(),
                        data: b
                            .get("data")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                    }),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    Outcome {
        content,
        is_error: result.get("isError").and_then(Value::as_bool) == Some(true),
    }
}

/// Runs a read tool and returns the structured answer (the JSON object the MCP
/// builds), or the reason it refused. This is what the benchmark's checks use
/// to ask the project whether the result came out right.
pub fn read(document: &SharedDocument, name: &str, input: Value) -> Result<Value, String> {
    let result = newera_mcp::call(document.clone(), name, input)?;
    let value = serde_json::to_value(&result).map_err(|e| e.to_string())?;
    if value.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(from_result(&value).text());
    }
    value.get("structuredContent").cloned().ok_or_else(|| {
        format!(
            "{name} answered without structure: {}",
            from_result(&value).text()
        )
    })
}

#[cfg(test)]
mod tests {
    use newera_core::{Document, SharedDocument};
    use serde_json::json;

    use super::*;

    /// The agent offers the browser editor's tools: those that depend on the
    /// person's machine stay out, and the drawing and review ones are there.
    #[test]
    fn the_agent_offers_the_portable_tools() {
        let names: Vec<String> = specs().into_iter().map(|t| t.name).collect();
        for needed in ["home", "create", "place", "layout", "cut_list", "lighting"] {
            assert!(names.iter().any(|n| n == needed), "{needed} is missing");
        }
        for local in ["feedback", "run_plugin", "edit_video", "file", "export"] {
            assert!(
                !names.iter().any(|n| n == local),
                "{local} should not be there"
            );
        }
        for always in ALWAYS_LOADED {
            assert!(
                names.iter().any(|n| n == always),
                "{always} is gone from the MCP"
            );
        }
    }

    /// Every tool has a description and an object schema, as the API requires.
    #[test]
    fn every_spec_is_what_the_api_accepts() {
        for spec in specs() {
            assert!(
                !spec.description.is_empty(),
                "{} has no description",
                spec.name
            );
            assert_eq!(spec.input_schema["type"], "object", "{}", spec.name);
        }
    }

    /// A tool runs on the document and changes what the next one reads.
    #[test]
    fn a_call_changes_the_document() {
        let doc = SharedDocument::new(Document::default());
        let made = run(
            &doc,
            "create",
            json!({"walls": [{"pts": [[0, 0], [400, 0], [400, 500], [0, 500]], "closed": true}],
                   "rooms": [{"name": "Bedroom", "at": [200, 250]}]}),
        );
        assert!(!made.is_error, "{}", made.text());
        assert_eq!(doc.read().home().rooms.len(), 1);
        let layout = read(&doc, "layout", json!({})).unwrap();
        assert!(layout.is_object(), "{layout}");
    }

    #[test]
    fn a_wrong_call_comes_back_as_an_error_to_fix() {
        let doc = SharedDocument::new(Document::default());
        assert!(run(&doc, "does_not_exist", json!({})).is_error);
        assert!(run(&doc, "feedback", json!({})).is_error);
        // Saving to an arbitrary path does not go through the agent.
        let save = run(
            &doc,
            "file",
            json!({"action": "save", "path": "../other.newera"}),
        );
        assert!(save.is_error, "{}", save.text());
        let bad = run(&doc, "create", json!({"walls": "this is not a list"}));
        assert!(bad.is_error, "{}", bad.text());
    }

    /// The tools run natively, so a file a call names would be opened from the
    /// disk: the agent opens only what the project already uses, and writes
    /// nothing.
    #[test]
    fn the_agent_reaches_no_file_outside_the_project() {
        let doc = SharedDocument::new(Document::default());
        for (tool, input) in [
            ("model", json!({"file": "/etc/passwd"})),
            (
                "edit_model",
                json!({"action": "replace", "ids": ["f1"], "file": "../x.obj"}),
            ),
            ("cut_list", json!({"path": "/tmp/cut.csv"})),
            (
                "update",
                json!({"ids": ["r1"], "floor": "img:/home/someone/photo.jpg 90x90"}),
            ),
        ] {
            let said = run(&doc, tool, input);
            assert!(said.is_error, "{tool}: {}", said.text());
            assert!(
                said.text().contains("the assistant"),
                "{tool}: {}",
                said.text()
            );
        }
        let mut home = newera_core::Home::default();
        home.furniture.push(newera_core::Furniture {
            model: Some("51/crown.obj".to_owned()),
            ..newera_core::Furniture::default()
        });
        let doc = SharedDocument::new(Document::new(home));
        assert_eq!(
            outside_the_project(&doc, "model", &json!({"file": "51/crown.obj"})),
            None,
            "a model the project uses can be inspected"
        );
    }
}
