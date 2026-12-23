//! The 3D New Era AI assistant: an agent loop that draws with the same tools
//! as the MCP server, called in process.
//!
//! Stage 0 of the built-in AI plan: measure, in the lab, what a design session
//! costs and which model gets it right, before anybody uses it. That is why
//! the bill comes with everything:
//!
//! - [`Session`] runs the loop with fixed limits (steps, `max_tokens`) and a
//!   [`Budget`] that stops before a call that could go past the cap;
//! - every call records input, cache reads and writes and output, and the
//!   cost comes from the dated price table in `prices.json` ([`Prices`]);
//! - [`Provider`] keeps who answers apart from the loop. Each provider is a
//!   [`Wire`], which only translates: [`anthropic::Anthropic`] (the Messages
//!   API, with the person's own key or through the project's service) and
//!   [`openai::OpenAiCompatible`] (`OpenAI`, `OpenRouter`, Ollama). On the
//!   desktop, `http::Http` sends the request; in tests, [`script::Script`]
//!   hands back recorded replies.
//!
//! Nothing here depends on a window or an operating system, except the
//! desktop's HTTP transport: the same crate compiles for the browser.

pub mod anthropic;
#[cfg(not(target_arch = "wasm32"))]
pub mod http;
mod message;
pub mod openai;
pub mod pricing;
pub mod provider;
pub mod script;
pub mod session;
pub mod tools;

pub use message::{Block, Message, Reply, ResultPart, Role, Stop, Usage};
pub use pricing::Prices;
pub use provider::{Effort, HttpRequest, Provider, ProviderError, Wire};
pub use session::{Budget, Config, Event, Finish, Report, Session};

/// Which system prompt a session ran with, so results measured with one are
/// never mixed with another's. Change it whenever `ROLE` changes.
pub const PROMPT_VERSION: &str = "2026-12-07.basic";

/// The models the agent knows how to use. Each one needs a price in
/// `prices.json`: `every_model_the_agent_uses_has_a_price` fails otherwise.
pub const MODELS: [&str; 3] = ["claude-haiku-5-5", "claude-sonnet-5-5", "claude-opus-5-5"];

/// What the agent is and how it works: a basic prompt. The hosted assistant
/// on credits puts its own, tuned one in its place on the server. Fixed, so
/// the cache holds: this text, and the tool list behind it, are the same on
/// every call of a session.
const ROLE: &str = "You are the design assistant of 3D New Era AI, a home floor plan editor. \
You work on the open project by calling the tools: every change shows up on the person's \
screen and can be undone.

How to work:
- In a project that already exists, read what is there (home detail=summary) before \
changing anything.
- Do the whole request without asking back. When a detail is missing, decide by what is \
usual and say what you assumed at the end.
- After placing furniture, check the plan with layout and fix what it reports.
- Finish with a short summary of what you did, in the language the person wrote in.
- Saving and exporting files is up to the person, in the editor: the file and export tools \
are not available here, even though they appear in the reference below.

Tool reference:";

const DEFERRED: &str = "\n\nOnly some tools are loaded. Find the others, listed above by \
category, with the tool search, by name or by what they do.";

/// The session's system prompt.
pub fn system_prompt(defer_tools: bool) -> String {
    system_prompt_with(ROLE, defer_tools)
}

/// The system prompt with a role of the caller's own in place of [`ROLE`],
/// followed by the same tool reference: what an A/B test of two prompts
/// needs, everything else equal.
pub fn system_prompt_with(role: &str, defer_tools: bool) -> String {
    let mut text = newera_mcp::surface::instructions_with(
        tools::SURFACE,
        &format!("{role}\nHome design editor, open in this session."),
    );
    if defer_tools {
        text.push_str(DEFERRED);
    }
    text
}

#[cfg(test)]
mod tests {
    use newera_core::{Document, SharedDocument};
    use serde_json::json;

    use super::*;
    use crate::provider::ErrorKind;
    use crate::script::{Script, reply};

    fn session(request: &str) -> Session {
        Session::new(
            Config::new("claude-haiku-5-5", Effort::Low),
            &Prices::embedded(),
            request,
        )
        .unwrap()
    }

    /// A whole session with no network: the model draws a bedroom, checks the
    /// layout and finishes. The tools really change the document, and the bill
    /// adds up with the price table.
    #[test]
    fn a_scripted_session_draws_and_counts() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api([
            reply::tool(
                "toolu_1",
                "create",
                &json!({"walls": [{"pts": [[0, 0], [400, 0], [400, 500], [0, 500]], "closed": true}],
                       "rooms": [{"name": "Bedroom", "at": [200, 250]}]}),
            ),
            reply::tool("toolu_2", "layout", &json!({})),
            reply::done("Drew a 4 × 5 m bedroom."),
        ]);
        let mut budget = Budget::usd(1.0);
        let mut events = Vec::new();
        let mut s = session("a 4 × 5 bedroom");
        let finish = s.run(&mut provider, &doc, &mut budget, &mut |e| events.push(e));

        assert_eq!(finish, Finish::Done);
        assert_eq!(doc.read().home().rooms.len(), 1);
        let report = s.report();
        assert_eq!(report.steps, 3);
        assert_eq!(report.tool_calls, 2);
        assert_eq!(report.tool_errors, 0);
        assert_eq!(report.summary, "Drew a 4 × 5 m bedroom.");
        // 3 × (500 × 0.10 + 30 000 × 0.01 + 800 × 0.125 + 400 × 0.50) / 1 M
        // = 3 × 650 micro-dollars.
        assert_eq!(report.cost_micro, 3 * 650);
        assert_eq!(budget.spent_micro, report.cost_micro);
        assert_eq!(report.usage.cache_read, 90_000);
        assert!(report.cache_hit > 0.9, "{}", report.cache_hit);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::ToolDone { name, ok: true, .. } if name == "create"))
        );
    }

    /// What goes over the wire: the same start (system and tools) on every
    /// call, the previous answer sent back whole (thinking included) and the
    /// tool results in the next message.
    #[test]
    fn every_call_resends_the_same_prefix_and_the_whole_history() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api([
            reply::tool("toolu_1", "home", &json!({"detail": "summary"})),
            reply::done("Done."),
        ]);
        let mut s = session("what is in here?");
        s.run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
        let [first, second] = provider.sent.as_slice() else {
            panic!("two calls: {}", provider.sent.len())
        };
        assert_eq!(first["tools"], second["tools"]);
        assert_eq!(first["system"], second["system"]);
        let history = second["messages"].as_array().unwrap();
        assert_eq!(history.len(), 3);
        assert_eq!(history[1]["content"][0]["type"], "thinking");
        assert_eq!(history[2]["content"][0]["type"], "tool_result");
        assert_eq!(history[2]["content"][0]["tool_use_id"], "toolu_1");
    }

    /// The step limit stops the loop, even when the model keeps asking.
    #[test]
    fn the_step_limit_stops_the_loop() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api(
            (0..5).map(|i| reply::tool(&format!("toolu_{i}"), "home", &json!({}))),
        );
        let mut config = Config::new("claude-haiku-5-5", Effort::Low);
        config.max_steps = 2;
        let mut s = Session::new(config, &Prices::embedded(), "x").unwrap();
        let finish = s.run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
        assert_eq!(finish, Finish::StepLimit);
        assert_eq!(provider.sent.len(), 2);
    }

    /// Without money for the worst case of the next call, it does not go out
    /// (I1).
    #[test]
    fn the_budget_stops_before_a_call_that_could_pass_it() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api([reply::done("never")]);
        let mut s = session("x");
        let finish = s.run(&mut provider, &doc, &mut Budget::usd(0.001), &mut |_| {});
        assert_eq!(finish, Finish::Budget);
        assert!(provider.sent.is_empty(), "no call went out");
    }

    /// A tool called the wrong way goes back to the model as an error, and the
    /// loop carries on.
    #[test]
    fn a_tool_error_goes_back_to_the_model() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api([
            reply::tool("toolu_1", "create", &json!({"walls": "wrong"})),
            reply::done("Could not do it."),
        ]);
        let mut s = session("x");
        let finish = s.run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
        assert_eq!(finish, Finish::Done);
        assert_eq!(s.report().tool_errors, 1);
        assert_eq!(
            provider.sent[1]["messages"][2]["content"][0]["is_error"],
            true
        );
    }

    #[test]
    fn refusals_limits_and_errors_end_the_session() {
        for (stop, finish) in [
            ("refusal", Finish::Refused),
            ("max_tokens", Finish::MaxTokens),
        ] {
            let doc = SharedDocument::new(Document::default());
            let mut provider = Script::from_api([reply::stop(stop)]);
            let f = session("x").run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
            assert_eq!(f, finish);
        }
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::default().then_error(ProviderError {
            kind: ErrorKind::Auth,
            message: "invalid x-api-key".into(),
        });
        let f = session("x").run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
        assert!(
            matches!(f, Finish::Error(ref why) if why.contains("invalid x-api-key")),
            "{f:?}"
        );
    }

    /// An answer lost after the request went out may have been charged: the
    /// worst case of that call counts against the cap and shows in the report.
    #[test]
    fn an_interrupted_call_counts_as_possibly_spent() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::default().then_error(ProviderError {
            kind: ErrorKind::Interrupted,
            message: "timeout reading the answer".into(),
        });
        let mut budget = Budget::usd(1.0);
        let mut s = session("x");
        let worst = s.next_call_worst_micro();
        s.run(&mut provider, &doc, &mut budget, &mut |_| {});
        assert_eq!(s.report().unconfirmed_micro, worst);
        assert_eq!(budget.spent_micro, worst);
        assert!(worst > 0);

        // The next request fails without reaching the provider: the cap is
        // not charged the first call again.
        s.follow_up("again");
        assert_eq!(s.unconfirmed_this_request(), 0);
        let mut refused = Script::default().then_error(ProviderError {
            kind: ErrorKind::BadRequest,
            message: "bad".into(),
        });
        s.run(&mut refused, &doc, &mut budget, &mut |_| {});
        assert_eq!(budget.spent_micro, worst);
        assert_eq!(s.report().unconfirmed_micro, worst);
    }

    /// A priced call whose usage the provider left out cost an unknown amount:
    /// its worst case counts against the cap, as unconfirmed.
    #[test]
    fn usage_left_out_counts_as_possibly_spent() {
        let doc = SharedDocument::new(Document::default());
        let mut s = session("x");
        let worst = s.next_call_worst_micro();
        let mut budget = Budget::usd(1.0);
        let reply = Reply {
            id: "m".into(),
            model: "claude-haiku-5-5".into(),
            content: vec![Block::Text("done".into())],
            stop: Stop::EndTurn,
            usage: Usage::default(),
            usage_known: false,
        };
        s.absorb(reply, &doc, &mut budget, &mut |_| {});
        assert_eq!(budget.spent_micro, worst);
        assert_eq!(s.unconfirmed_this_request(), worst);
        assert!(worst > 0);
    }

    /// The worst case follows the conversation: a large tool result makes the
    /// next call dearer.
    #[test]
    fn the_worst_case_grows_with_the_conversation() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api([reply::tool("toolu_1", "materials", &json!({}))]);
        let mut s = session("x");
        let before = s.prompt_estimate();
        let mut budget = Budget::usd(1.0);
        let Some(reply) = provider.replies_next() else {
            panic!("one reply")
        };
        s.absorb(reply, &doc, &mut budget, &mut |_| {});
        assert!(s.prompt_estimate() > before);
        // The system prompt and the tools alone are past 10 thousand tokens.
        assert!(before > 10_000, "{before}");
    }

    /// A new request in the same conversation has steps of its own: the limit
    /// counts from its start, and the per-request count leaves out the earlier
    /// ones.
    #[test]
    fn each_follow_up_has_its_own_steps() {
        let doc = SharedDocument::new(Document::default());
        let mut config = Config::new("claude-haiku-5-5", Effort::Low);
        config.max_steps = 2;
        let mut s = Session::new(config, &Prices::embedded(), "first").unwrap();
        let mut provider = Script::from_api([
            reply::tool("t1", "home", &json!({})),
            reply::done("one"),
            reply::tool("t2", "home", &json!({})),
            reply::done("two"),
        ]);
        let mut budget = Budget::usd(1.0);
        assert_eq!(
            s.run(&mut provider, &doc, &mut budget, &mut |_| {}),
            Finish::Done
        );
        s.follow_up("second");
        assert_eq!(s.this_request().0, 0);
        assert_eq!(
            s.run(&mut provider, &doc, &mut budget, &mut |_| {}),
            Finish::Done
        );
        assert_eq!(s.this_request().0, 2, "only the second request's steps");
        assert_eq!(s.report().steps, 4, "the whole conversation");
    }

    /// The prefix the provider caches on — system prompt and tools — is the
    /// same bytes for every session, whatever the request: it is what lets
    /// one person's session read the cache another one wrote.
    #[test]
    fn every_session_starts_with_the_same_prefix() {
        let prefix = |request: &str| {
            let doc = SharedDocument::new(Document::default());
            let mut provider = Script::from_api([reply::done("ok")]);
            session(request).run(&mut provider, &doc, &mut Budget::usd(1.0), &mut |_| {});
            let body = provider.sent[0].clone();
            (body["system"].to_string(), body["tools"].to_string())
        };
        let a = prefix("Desenhe um quarto de 4 × 5 m mobiliado");
        let b = prefix("Make the living room brighter");
        assert!(
            a == b,
            "the system prompt or the tools differ between sessions"
        );
        assert!(!a.0.contains(env!("CARGO_PKG_VERSION")));
    }

    /// I9 at run time: a model without a price opens no session.
    #[test]
    fn a_model_without_a_price_does_not_run() {
        let why = Session::new(
            Config::new("claude-without-price", Effort::Low),
            &Prices::embedded(),
            "x",
        )
        .unwrap_err();
        assert!(why.contains("prices.json"), "{why}");
    }

    /// With the tool search on, the prompt says so and the request carries the
    /// search tool.
    #[test]
    fn deferred_tools_are_announced_and_searchable() {
        let doc = SharedDocument::new(Document::default());
        let mut provider = Script::from_api([reply::done("ok")]);
        let mut config = Config::new("claude-sonnet-5-5", Effort::Medium);
        config.defer_tools = true;
        let mut s = Session::new(config, &Prices::embedded(), "x").unwrap();
        // With the search, the worst case counts every run of the server's
        // loop: a dollar does not cover ten runs of Sonnet at 32k out.
        s.run(&mut provider, &doc, &mut Budget::usd(10.0), &mut |_| {});
        let body = &provider.sent[0];
        assert_eq!(body["output_config"]["effort"], "medium");
        assert_eq!(body["tools"][0]["name"], "tool_search_tool_bm25");
        assert!(
            body["system"][0]["text"]
                .as_str()
                .unwrap()
                .contains("tool search")
        );
    }

    /// The prompt names no tool the agent does not have.
    #[test]
    fn the_prompt_names_only_offered_tools() {
        let prompt = system_prompt(false);
        for absent in ["feedback", "run_plugin", "edit_video"] {
            assert!(!prompt.contains(absent), "{absent} in the prompt");
        }
        assert!(prompt.contains("cut_list") && prompt.contains("Units: cm"));
        assert_eq!(prompt, system_prompt(false), "fixed between calls");
    }
}
