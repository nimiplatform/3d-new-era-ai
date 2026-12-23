//! The plugin's skills, offered as MCP prompts.
//!
//! The skills in `plugin/skills` teach an agent the order of work — design a
//! home, trace a scanned plan, plan a kitchen — but only reach the people
//! who install the plugin. Someone who adds the server as a connector (Claude
//! on the web and on the phone, `ChatGPT`, any MCP client) gets the same texts
//! here: the client lists them as prompts the person picks, and the text goes
//! into the conversation with the person's request after it.
//!
//! The texts are copies kept beside this file — the service is built from
//! `crates/` alone — and a test keeps them equal to the plugin's.

use serde_json::{Value, json};

/// The skills: name, title, and the `SKILL.md` as the plugin ships it.
const SKILLS: [(&str, &str, &str); 3] = [
    (
        "design-a-home",
        "Design a home",
        include_str!("prompts/design-a-home.md"),
    ),
    (
        "trace-a-floor-plan",
        "Trace a floor plan",
        include_str!("prompts/trace-a-floor-plan.md"),
    ),
    (
        "kitchens-and-joinery",
        "Kitchens and joinery",
        include_str!("prompts/kitchens-and-joinery.md"),
    ),
];

/// The one argument every prompt takes: what the person wants, in their words.
const REQUEST: &str = "request";

/// A `SKILL.md` split into the `description` of its front matter and the
/// text after it. A Windows checkout ends its lines with `\r\n`: the text
/// comes out with `\n` either way.
fn parts(skill: &str) -> (String, String) {
    let skill = skill.replace("\r\n", "\n");
    let Some((front, body)) = skill
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
    else {
        return (String::new(), skill.trim().to_owned());
    };
    let description = front
        .lines()
        .find_map(|line| line.strip_prefix("description:"))
        .map_or("", str::trim);
    (description.to_owned(), body.trim().to_owned())
}

/// What `prompts/list` answers.
pub fn list() -> Value {
    let prompts: Vec<Value> = SKILLS
        .iter()
        .map(|(name, title, skill)| {
            json!({
                "name": name,
                "title": title,
                "description": parts(skill).0,
                "arguments": [{
                    "name": REQUEST,
                    "description": "What you want, in your own words (optional).",
                    "required": false,
                }],
            })
        })
        .collect();
    json!({ "prompts": prompts })
}

/// What `prompts/get` answers for `name`, with the person's request after the
/// skill, or `None` for a prompt this server does not have.
pub fn get(name: &str, arguments: Option<&serde_json::Map<String, Value>>) -> Option<Value> {
    let (_, title, skill) = SKILLS.iter().find(|(n, _, _)| *n == name)?;
    let (description, body) = parts(skill);
    let request = arguments
        .and_then(|a| a.get(REQUEST))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|r| !r.is_empty());
    let text = match request {
        Some(request) => format!("{body}\n\n---\n\nMy request: {request}"),
        None => body,
    };
    Some(json!({
        "description": format!("{title}: {description}"),
        "messages": [{
            "role": "user",
            "content": { "type": "text", "text": text },
        }],
    }))
}

#[cfg(test)]
mod tests {
    use super::{SKILLS, get, list, parts};

    /// The copies here are the plugin's skills, word for word, in both
    /// plugins: an edit to one place that misses the other fails here.
    #[test]
    fn the_prompts_are_the_plugin_skills() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        for (name, _, skill) in SKILLS {
            for plugin in ["plugin", "plugin-desktop"] {
                let path = format!("{root}/{plugin}/skills/{name}/SKILL.md");
                let shipped =
                    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                assert_eq!(
                    skill, shipped,
                    "crates/newera-mcp/src/prompts/{name}.md differs from {path}: copy it over"
                );
            }
        }
    }

    /// Every skill the plugin ships is a prompt.
    #[test]
    fn every_plugin_skill_is_a_prompt() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugin/skills");
        let mut shipped: Vec<String> = std::fs::read_dir(dir)
            .expect("plugin/skills")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        shipped.sort();
        let mut offered: Vec<String> = SKILLS.iter().map(|(n, _, _)| (*n).to_owned()).collect();
        offered.sort();
        assert_eq!(shipped, offered);
    }

    #[test]
    fn the_list_is_what_clients_read() {
        let listed = list();
        let parsed: rmcp::model::ListPromptsResult =
            serde_json::from_value(listed.clone()).expect("a prompts/list result");
        assert_eq!(parsed.prompts.len(), SKILLS.len());
        for prompt in listed["prompts"].as_array().expect("prompts") {
            assert!(
                prompt["description"].as_str().is_some_and(|d| d.len() > 20),
                "{prompt} has no description"
            );
            assert!(prompt["title"].is_string());
        }
    }

    #[test]
    fn a_prompt_carries_the_skill_and_the_request() {
        let mut arguments = serde_json::Map::new();
        arguments.insert("request".into(), "Uma cozinha em L de 3 m".into());
        let got = get("kitchens-and-joinery", Some(&arguments)).expect("a prompt");
        let parsed: rmcp::model::GetPromptResult =
            serde_json::from_value(got.clone()).expect("a prompts/get result");
        assert_eq!(parsed.messages.len(), 1);
        let text = got["messages"][0]["content"]["text"]
            .as_str()
            .expect("text");
        assert!(text.contains("cabinet_run"), "the skill's text: {text}");
        assert!(text.ends_with("My request: Uma cozinha em L de 3 m"));
        assert!(!text.starts_with("---"), "the front matter stays out");
    }

    #[test]
    fn without_a_request_it_is_the_skill_alone() {
        let got = get("design-a-home", None).expect("a prompt");
        let text = got["messages"][0]["content"]["text"]
            .as_str()
            .expect("text");
        assert!(!text.contains("My request"));
        assert_eq!(text, parts(SKILLS[0].2).1);
    }

    /// A Windows checkout gives the files `\r\n` line ends.
    #[test]
    fn windows_line_ends_read_the_same() {
        let crlf =
            "---\r\nname: x\r\ndescription: Does a thing.\r\n---\r\n\r\n# X\r\n\r\nBody.\r\n";
        let (description, body) = parts(crlf);
        assert_eq!(description, "Does a thing.");
        assert_eq!(body, "# X\n\nBody.");
    }

    #[test]
    fn an_unknown_prompt_is_none() {
        assert!(get("nothing", None).is_none());
    }
}
