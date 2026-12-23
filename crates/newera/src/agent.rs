//! `newera agent "request"`: the AI assistant from the command line.
//!
//! Runs one `newera-agent` session against the Anthropic API, on a project
//! opened from disk or an empty one, prints its progress on stderr and, at the
//! end, the session's usage and cost as JSON on stdout. It is the tool of the
//! built-in assistant's first stage: measuring what a session really costs
//! before the assistant gets a panel in the editor.

use std::io::Write as _;
use std::path::PathBuf;

use anyhow::Context as _;
use clap::Args;
use newera_agent::{Budget, Config, Effort, Event, Prices, Session, pricing::usd};
use newera_core::SharedDocument;

#[derive(Debug, Args)]
pub(crate) struct AgentArgs {
    /// What to ask the assistant, in words.
    pub(crate) request: String,
    /// Model (it needs a price in prices.json).
    #[arg(long, default_value = "claude-haiku-5-5")]
    model: String,
    /// Effort: low, medium or high. Medium is the default the stage-0
    /// benchmark chose: Haiku 5.5 at medium passed 95% of the tasks at about
    /// US$ 0.02 a request.
    #[arg(long, default_value = "medium")]
    effort: Effort,
    /// Project (.newera) the assistant works on; without it, an empty one.
    #[arg(long)]
    pub(crate) project: Option<PathBuf>,
    /// Tool search with `defer_loading` instead of every tool loaded.
    #[arg(long)]
    defer_tools: bool,
    /// Most calls to the model.
    #[arg(long, default_value_t = newera_agent::session::DEFAULT_MAX_STEPS)]
    max_steps: u32,
    /// Most output per call, in tokens.
    #[arg(long, default_value_t = newera_agent::session::DEFAULT_MAX_TOKENS)]
    max_tokens: u32,
    /// Spending cap for the session, in dollars: a call that could go past it
    /// is not made.
    #[arg(long, default_value_t = 1.0, value_parser = dollars)]
    max_usd: f64,
    /// Saves the resulting project to this file (.newera).
    #[arg(long)]
    save: Option<PathBuf>,
}

/// A spending cap: a finite amount, zero or more. Infinity would be no cap.
fn dollars(text: &str) -> Result<f64, String> {
    let usd: f64 = text.parse().map_err(|e| format!("{e}"))?;
    if usd.is_finite() && usd >= 0.0 {
        Ok(usd)
    } else {
        Err(format!(
            "{text} is not an amount of dollars (a finite number, 0 or more)"
        ))
    }
}

/// Runs the session and prints the report. Exits with an error when the
/// session did not end well (a limit, a refusal, an error), so scripts can
/// tell.
pub(crate) fn run(document: &SharedDocument, args: &AgentArgs) -> anyhow::Result<()> {
    let prices = Prices::embedded();
    let mut config = Config::new(&args.model, args.effort);
    config.defer_tools = args.defer_tools;
    config.max_steps = args.max_steps;
    config.max_tokens = args.max_tokens;
    // The model is checked before the key: without a price there is no session.
    let mut session = Session::new(config, &prices, &args.request).map_err(anyhow::Error::msg)?;
    let mut provider = newera_agent::http::Http::new(
        newera_agent::anthropic::Anthropic::from_env().map_err(anyhow::Error::msg)?,
    );
    let mut budget = Budget::usd(args.max_usd);

    let mut err = std::io::stderr().lock();
    let _ = writeln!(
        err,
        "newera agent: {} at {} effort ({}), up to {} steps and US$ {:.2}",
        args.model,
        args.effort.as_str(),
        if args.defer_tools {
            "tool search"
        } else {
            "every tool loaded"
        },
        args.max_steps,
        args.max_usd
    );
    let finish = session.run(&mut provider, document, &mut budget, &mut |event| {
        let _ = match event {
            Event::Text(text) => writeln!(err, "\n{}\n", text.trim()),
            Event::ToolCalled { name, input } => {
                writeln!(err, "→ {name} {}", clip(&input.to_string(), 160))
            }
            Event::ToolDone { name, ok, said } => writeln!(
                err,
                "  {} {name}: {}",
                if ok { "✓" } else { "✗" },
                clip(&said.replace('\n', " "), 200)
            ),
            Event::Call(call) => writeln!(
                err,
                "[step {}] {:?} · input {} · cache read {} · cache written {} · output {} · US$ {:.4}",
                call.step,
                call.stop,
                call.usage.input,
                call.usage.cache_read,
                call.usage.cache_write,
                call.usage.output,
                usd(call.cost_micro)
            ),
        };
    });

    let report = session.report();
    let _ = writeln!(
        err,
        "end: {:?} in {} steps, US$ {:.4}, {:.0}% of the input from the cache",
        finish,
        report.steps,
        report.cost_usd,
        report.cache_hit * 100.0
    );
    if report.unconfirmed_micro > 0 {
        let _ = writeln!(
            err,
            "warning: a call went out and its answer was lost; it may have cost up to US$ {:.4} more",
            usd(report.unconfirmed_micro)
        );
    }
    // The report goes out before saving: the session has already cost, and a
    // failed save must not hide how much.
    println!("{}", serde_json::to_string_pretty(&report)?);
    if let Some(path) = &args.save {
        let doc = document.read();
        let saved = newera_core::save_project_report(&doc, path)
            .with_context(|| format!("could not save {}", path.display()))?;
        let _ = writeln!(err, "project saved to {}", path.display());
        for missing in &saved.missing {
            let _ = writeln!(err, "  missing from the file: {}", missing.display());
        }
    }
    anyhow::ensure!(
        finish == newera_agent::Finish::Done,
        "the session did not finish: {finish:?}"
    );
    Ok(())
}

/// Cuts a long text down to one progress line.
fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::dollars;

    /// Infinity or not a number would leave the session with no cap; zero and
    /// any finite amount are caps.
    #[test]
    fn the_cap_is_a_finite_amount() {
        for bad in ["inf", "+inf", "infinity", "NaN", "-1", "abc"] {
            assert!(dollars(bad).is_err(), "{bad}");
        }
        assert_eq!(dollars("0"), Ok(0.0));
        assert_eq!(dollars("2.5"), Ok(2.5));
        assert_eq!(newera_agent::Budget::usd(f64::INFINITY).cap_micro, 0);
    }
}
