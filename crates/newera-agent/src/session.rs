//! The agent's loop: model → tools → model, until it finishes or hits a
//! limit.
//!
//! A [`Session`] keeps the conversation, the fixed limits (steps,
//! `max_tokens`) and the bill of every call. The loop is written in steps
//! ([`Session::request`] builds the next call, [`Session::absorb`] digests the
//! answer and runs the tools) so that an asynchronous transport (the
//! browser's `fetch`) drives the same session without a second loop.
//! [`Session::run`] is the desktop's synchronous driver.

use newera_core::SharedDocument;
use serde::Serialize;

use crate::pricing::{ModelPrice, Prices, usd};
use crate::provider::{Effort, ErrorKind, Provider, ProviderError, ToolLoading, ToolSpec, Turn};
use crate::tools::{ALWAYS_LOADED, Outcome};
use crate::{Block, Message, Reply, Role, Stop, Usage};

/// Steps (calls to the model) per session, unless told otherwise.
pub const DEFAULT_MAX_STEPS: u32 = 30;
/// Most output per call. Fixed per session: it goes into the reserved worst
/// case.
pub const DEFAULT_MAX_TOKENS: u32 = 32_000;

/// How many times one request can run the model on the server before the
/// server pauses its loop (`pause_turn`): what a request that uses a server
/// tool, the tool search, can cost at most, in model runs.
pub const SERVER_LOOP_RUNS: u64 = 10;

/// How the session runs. None of it changes halfway.
#[derive(Debug, Clone)]
pub struct Config {
    pub model: String,
    pub effort: Effort,
    pub max_steps: u32,
    pub max_tokens: u32,
    /// Tool search with `defer_loading` instead of every tool loaded.
    pub defer_tools: bool,
    /// A role of the caller's own in place of the built-in one (see
    /// [`crate::system_prompt_with`]), with a name for the reports.
    pub role: Option<(String, String)>,
    /// Let the provider clear the oldest tool results once the conversation
    /// grows past [`crate::anthropic::CLEAR_TRIGGER`] input tokens, keeping
    /// the last few: a long session then stays under the price step at 100k.
    /// On by default: on the benchmark's four longest tasks (Haiku 5.5,
    /// medium, 5 repetitions) it passed 18 of 20 against 16, for 72% less.
    pub clear_tool_results: bool,
}

impl Config {
    pub fn new(model: impl Into<String>, effort: Effort) -> Self {
        Self {
            model: model.into(),
            effort,
            max_steps: DEFAULT_MAX_STEPS,
            max_tokens: DEFAULT_MAX_TOKENS,
            defer_tools: false,
            role: None,
            clear_tool_results: true,
        }
    }
}

/// A spending cap in micro-dollars, which may hold for several sessions (the
/// whole benchmark) or for one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Budget {
    pub cap_micro: u64,
    pub spent_micro: u64,
}

impl Budget {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn usd(cap: f64) -> Self {
        Self {
            // A cap that is not a finite amount is no money: infinity would
            // be no cap at all.
            cap_micro: if cap.is_finite() {
                (cap.max(0.0) * 1_000_000.0).round() as u64
            } else {
                0
            },
            spent_micro: 0,
        }
    }

    pub fn left_micro(&self) -> u64 {
        self.cap_micro.saturating_sub(self.spent_micro)
    }
}

/// What happened, for whoever draws the progress.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The model wrote.
    Text(String),
    /// The model called a tool.
    ToolCalled {
        name: String,
        input: serde_json::Value,
    },
    /// The tool answered.
    ToolDone {
        name: String,
        ok: bool,
        said: String,
    },
    /// A call to the model ended, with its usage and cost.
    Call(CallRecord),
}

/// How the session ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "detail")]
pub enum Finish {
    /// The model said it was done.
    Done,
    /// It reached the most steps allowed.
    StepLimit,
    /// An answer went past `max_tokens`.
    MaxTokens,
    /// The provider refused the request.
    Refused,
    /// The next call could go past the spending cap.
    Budget,
    /// The person asked it to stop.
    Stopped,
    /// A provider or network error.
    Error(String),
}

/// The bill of one call to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CallRecord {
    pub step: u32,
    pub id: String,
    pub model: String,
    pub stop: Stop,
    pub usage: Usage,
    pub cost_micro: u64,
    /// Tools asked for in this answer.
    pub tools: Vec<String>,
}

/// A session's summary, what `newera agent` prints at the end.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub model: String,
    pub effort: Effort,
    pub defer_tools: bool,
    pub max_steps: u32,
    pub max_tokens: u32,
    /// The system prompt's version ([`crate::PROMPT_VERSION`]), or the name
    /// of the role given in its place.
    pub prompt_version: String,
    pub prices_checked: String,
    /// False when the model is not in the table: the costs are zero because
    /// they are unknown, not because the session was free.
    pub priced: bool,
    pub finish: Finish,
    pub steps: u32,
    pub tool_calls: u32,
    pub tool_errors: u32,
    pub usage: Usage,
    pub cost_micro: u64,
    pub cost_usd: f64,
    /// The worst case of a call that went out and whose answer got lost: it
    /// may have been charged, and it is not in `cost_micro`.
    pub unconfirmed_micro: u64,
    /// Share of the input that came from the cache.
    pub cache_hit: f64,
    pub calls: Vec<CallRecord>,
    /// The model's last text: what it says it did.
    pub summary: String,
}

/// A conversation with the model about a document.
#[derive(Debug)]
pub struct Session {
    config: Config,
    price: Option<ModelPrice>,
    prices_checked: String,
    system: String,
    tools: Vec<ToolSpec>,
    loading: ToolLoading,
    messages: Vec<Message>,
    calls: Vec<CallRecord>,
    tool_calls: u32,
    tool_errors: u32,
    finish: Option<Finish>,
    /// The worst case of a call whose answer got lost.
    unconfirmed_micro: u64,
    /// Where, in `calls`, the current request starts.
    request_start: usize,
    /// What was unconfirmed when the current request started.
    unconfirmed_before: u64,
}

/// What the loop does next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// Call the model again.
    Call,
    Finished(Finish),
}

impl Session {
    /// A new session. Refuses a model with no price in the table (I9): with no
    /// price there is no bill, and with no bill there is no cap. Every session
    /// paid by the project, and the benchmark's, goes this way.
    pub fn new(config: Config, prices: &Prices, request: &str) -> Result<Self, String> {
        let price = *prices.check(&config.model)?;
        Ok(Self::with_price(
            config,
            Some(price),
            &prices.checked,
            request,
        ))
    }

    /// A session with the person's own key on a model the table does not know
    /// (an `OpenAI` model, a local one): it runs with the same step and output
    /// limits, but with no estimated cost and no dollar cap. The money is
    /// theirs, and their provider is the one that charges.
    pub fn unpriced(config: Config, prices: &Prices, request: &str) -> Self {
        let price = prices.get(&config.model).copied();
        Self::with_price(config, price, &prices.checked, request)
    }

    fn with_price(config: Config, price: Option<ModelPrice>, checked: &str, request: &str) -> Self {
        let loading = if config.defer_tools {
            ToolLoading::Deferred {
                always: ALWAYS_LOADED.iter().map(|s| (*s).to_owned()).collect(),
            }
        } else {
            ToolLoading::All
        };
        Self {
            system: match &config.role {
                Some((_, role)) => crate::system_prompt_with(role, config.defer_tools),
                None => crate::system_prompt(config.defer_tools),
            },
            tools: crate::tools::specs(),
            price,
            prices_checked: checked.to_owned(),
            loading,
            messages: vec![Message::user(request)],
            calls: Vec::new(),
            tool_calls: 0,
            tool_errors: 0,
            finish: None,
            unconfirmed_micro: 0,
            request_start: 0,
            unconfirmed_before: 0,
            config,
        }
    }

    /// A new request in the same conversation, after the previous one ended:
    /// the model remembers what it did, and the cache of the start still holds.
    ///
    /// Each request has steps of its own: the limit counts from its start, and
    /// [`Session::this_request`] says what it used.
    pub fn follow_up(&mut self, request: &str) {
        self.messages.push(Message::user(request));
        self.finish = None;
        self.request_start = self.calls.len();
        self.unconfirmed_before = self.unconfirmed_micro;
    }

    /// The unconfirmed spending of the current request only: what a caller
    /// that keeps the session for the next request adds to what it shows.
    pub fn unconfirmed_this_request(&self) -> u64 {
        self.unconfirmed_micro - self.unconfirmed_before
    }

    /// Steps, usage and cost of the current request only (since the last
    /// [`Session::follow_up`]), for per-request telemetry.
    pub fn this_request(&self) -> (u32, Usage, u64) {
        let calls = &self.calls[self.request_start.min(self.calls.len())..];
        let mut usage = Usage::default();
        for call in calls {
            usage.add(&call.usage);
        }
        (
            u32::try_from(calls.len()).unwrap_or(u32::MAX),
            usage,
            calls.iter().map(|c| c.cost_micro).sum(),
        )
    }

    /// Whether the cost is known (the model is in the price table).
    pub fn priced(&self) -> bool {
        self.price.is_some()
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn calls(&self) -> &[CallRecord] {
        &self.calls
    }

    /// What may have been charged without an answer (an interrupted call), in
    /// micro-dollars: it counts against the cap as if it had been spent.
    pub fn unconfirmed_micro(&self) -> u64 {
        self.unconfirmed_micro
    }

    /// How much this session has spent so far.
    pub fn cost_micro(&self) -> u64 {
        self.calls.iter().map(|c| c.cost_micro).sum()
    }

    /// The next call, as the provider receives it.
    pub fn request(&self) -> Turn<'_> {
        Turn {
            model: &self.config.model,
            effort: self.config.effort,
            max_tokens: self.config.max_tokens,
            system: &self.system,
            tools: &self.tools,
            loading: &self.loading,
            messages: &self.messages,
            clear_tool_results: self.config.clear_tool_results,
        }
    }

    /// The next call's prompt tokens, erring high: the system prompt, the tools
    /// and the whole conversation, at about 3 bytes per token (text and JSON
    /// come close to 4). An image counts as 1600 tokens, the most a scaled-down
    /// render takes; its base64 says nothing about what it costs.
    pub fn prompt_estimate(&self) -> u64 {
        const IMAGE_TOKENS: u64 = 1_600;
        let mut bytes = self.system.len() as u64;
        let mut images = 0;
        for tool in &self.tools {
            bytes += (tool.name.len()
                + tool.description.len()
                + tool.input_schema.to_string().len()) as u64;
        }
        for message in &self.messages {
            for block in &message.content {
                bytes += match block {
                    Block::Text(t) => t.len(),
                    Block::ToolUse { name, input, .. } => name.len() + input.to_string().len(),
                    Block::ToolResult { content, .. } => content
                        .iter()
                        .map(|p| match p {
                            crate::ResultPart::Text(t) => t.len(),
                            crate::ResultPart::Image { .. } => {
                                images += 1;
                                0
                            }
                        })
                        .sum(),
                    Block::Opaque(v) => v.to_string().len(),
                } as u64;
            }
        }
        bytes.div_ceil(3) + images * IMAGE_TOKENS
    }

    /// The worst possible cost of the next call, by the prompt it will really
    /// carry and `max_tokens` of output.
    ///
    /// With the tool search, one request can run the model several times on
    /// the server (search, then answer), each run reading the prompt again and
    /// writing up to `max_tokens`; the server stops its loop after
    /// [`SERVER_LOOP_RUNS`] with `pause_turn`. The worst case counts them all.
    pub fn next_call_worst_micro(&self) -> u64 {
        let runs = if self.config.defer_tools {
            SERVER_LOOP_RUNS
        } else {
            1
        };
        self.price.map_or(0, |p| {
            p.worst_case_micro(self.prompt_estimate(), self.config.max_tokens)
                .saturating_mul(runs)
        })
    }

    /// Before calling: is there a step and money left?
    pub fn before_call(&mut self, budget: &Budget) -> Next {
        if let Some(finish) = &self.finish {
            return Next::Finished(finish.clone());
        }
        let step = u32::try_from(self.calls.len() - self.request_start).unwrap_or(u32::MAX);
        let finish = if step >= self.config.max_steps {
            Finish::StepLimit
        } else if self.next_call_worst_micro() > budget.left_micro() {
            Finish::Budget
        } else {
            return Next::Call;
        };
        self.finish = Some(finish.clone());
        Next::Finished(finish)
    }

    /// Digests an answer: counts the cost, runs the requested tools on the
    /// document and says whether the loop goes on.
    pub fn absorb(
        &mut self,
        reply: Reply,
        document: &SharedDocument,
        budget: &mut Budget,
        on_event: &mut dyn FnMut(Event),
    ) -> Next {
        self.absorb_with(reply, budget, on_event, &mut |_, name, input| {
            crate::tools::run(document, name, input)
        })
    }

    /// [`Session::absorb`], with the tool calls answered by `run` (the call's
    /// id, the tool's name and its input). The browser renders images in a
    /// worker, off the page's thread, and hands the answers in this way.
    pub fn absorb_with(
        &mut self,
        reply: Reply,
        budget: &mut Budget,
        on_event: &mut dyn FnMut(Event),
        run: &mut dyn FnMut(&str, &str, serde_json::Value) -> Outcome,
    ) -> Next {
        // A priced call whose usage the provider left out cost an unknown
        // amount: its worst case counts as spent, and as unconfirmed.
        let cost = match self.price {
            Some(p) if reply.usage_known => p.cost_micro(&reply.usage),
            Some(_) => {
                let worst = self.next_call_worst_micro();
                self.unconfirmed_micro += worst;
                budget.spent_micro += worst;
                0
            }
            None => 0,
        };
        budget.spent_micro += cost;
        let record = CallRecord {
            step: u32::try_from(self.calls.len() + 1).unwrap_or(u32::MAX),
            id: reply.id.clone(),
            model: reply.model.clone(),
            stop: reply.stop.clone(),
            usage: reply.usage,
            cost_micro: cost,
            tools: reply.tool_uses().map(|(_, n, _)| n.to_owned()).collect(),
        };
        self.calls.push(record.clone());
        let text = reply.text();
        if !text.trim().is_empty() {
            on_event(Event::Text(text));
        }
        on_event(Event::Call(record));

        let uses: Vec<(String, String, serde_json::Value)> = reply
            .tool_uses()
            .map(|(id, name, input)| (id.to_owned(), name.to_owned(), input.clone()))
            .collect();
        let stop = reply.stop.clone();
        self.messages.push(Message {
            role: Role::Assistant,
            content: reply.content,
        });

        let finish = match stop {
            Stop::ToolUse if !uses.is_empty() => {
                let mut results = Vec::with_capacity(uses.len());
                for (id, name, input) in uses {
                    on_event(Event::ToolCalled {
                        name: name.clone(),
                        input: input.clone(),
                    });
                    let Outcome { content, is_error } = run(&id, &name, input);
                    self.tool_calls += 1;
                    if is_error {
                        self.tool_errors += 1;
                    }
                    let outcome = Outcome {
                        content: content.clone(),
                        is_error,
                    };
                    on_event(Event::ToolDone {
                        name,
                        ok: !is_error,
                        said: outcome.text(),
                    });
                    results.push(Block::ToolResult {
                        tool_use_id: id,
                        content,
                        is_error,
                    });
                }
                // Every result in a single message: split up, they teach the
                // model not to ask for tools in parallel.
                self.messages.push(Message {
                    role: Role::User,
                    content: results,
                });
                return Next::Call;
            }
            // The server paused its own loop: sending the conversation again
            // resumes it.
            Stop::PauseTurn => return Next::Call,
            Stop::EndTurn | Stop::ToolUse => Finish::Done,
            Stop::MaxTokens => Finish::MaxTokens,
            Stop::Refusal => Finish::Refused,
            Stop::Other(why) => Finish::Error(format!("stop_reason {why}")),
        };
        self.finish = Some(finish.clone());
        Next::Finished(finish)
    }

    /// The person asked it to stop: the session ends before the next call.
    pub fn stop(&mut self) -> Finish {
        self.finish = Some(Finish::Stopped);
        Finish::Stopped
    }

    /// A provider error ends the session. If the request went out and the
    /// answer got lost, the provider may have charged: that call's worst case
    /// is noted as unconfirmed spending, and whoever drives the session adds
    /// it to the cap ([`Session::unconfirmed_micro`]).
    ///
    /// Returns how it ended and what this call adds to the unconfirmed
    /// spending, which is what the cap is to be charged now: the earlier calls'
    /// share was charged when they failed.
    pub fn fail(&mut self, error: &ProviderError) -> (Finish, u64) {
        let added = if error.kind == ErrorKind::Interrupted {
            self.next_call_worst_micro()
        } else {
            0
        };
        self.unconfirmed_micro += added;
        let finish = Finish::Error(error.to_string());
        self.finish = Some(finish.clone());
        (finish, added)
    }

    /// Runs the whole session, blocking, until it ends.
    pub fn run(
        &mut self,
        provider: &mut dyn Provider,
        document: &SharedDocument,
        budget: &mut Budget,
        on_event: &mut dyn FnMut(Event),
    ) -> Finish {
        loop {
            if let Next::Finished(finish) = self.before_call(budget) {
                return finish;
            }
            let reply = match provider.send(&self.request()) {
                Ok(reply) => reply,
                Err(error) => {
                    let (finish, added) = self.fail(&error);
                    budget.spent_micro += added;
                    return finish;
                }
            };
            if let Next::Finished(finish) = self.absorb(reply, document, budget, on_event) {
                return finish;
            }
        }
    }

    /// The session's summary so far.
    pub fn report(&self) -> Report {
        let mut usage = Usage::default();
        for call in &self.calls {
            usage.add(&call.usage);
        }
        let cost = self.cost_micro();
        #[allow(clippy::cast_precision_loss)]
        let cache_hit = if usage.prompt() == 0 {
            0.0
        } else {
            usage.cache_read as f64 / usage.prompt() as f64
        };
        let summary = self
            .messages
            .iter()
            .rev()
            .find(|m| m.role == Role::Assistant)
            .map(|m| {
                m.content
                    .iter()
                    .filter_map(|b| match b {
                        Block::Text(t) => Some(t.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        Report {
            model: self.config.model.clone(),
            effort: self.config.effort,
            defer_tools: self.config.defer_tools,
            max_steps: self.config.max_steps,
            max_tokens: self.config.max_tokens,
            prompt_version: self.config.role.as_ref().map_or_else(
                || crate::PROMPT_VERSION.to_owned(),
                |(name, _)| name.clone(),
            ),
            prices_checked: self.prices_checked.clone(),
            priced: self.price.is_some(),
            finish: self
                .finish
                .clone()
                .unwrap_or(Finish::Error("in progress".into())),
            steps: u32::try_from(self.calls.len()).unwrap_or(u32::MAX),
            tool_calls: self.tool_calls,
            tool_errors: self.tool_errors,
            usage,
            cost_micro: cost,
            cost_usd: usd(cost),
            unconfirmed_micro: self.unconfirmed_micro,
            cache_hit,
            calls: self.calls.clone(),
            summary,
        }
    }
}
