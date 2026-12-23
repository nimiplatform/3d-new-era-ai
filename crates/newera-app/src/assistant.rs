//! The AI assistant inside the editor: the person asks in words and it draws
//! in the open project, with the same tools as the MCP server (stage 1 of the
//! built-in AI plan).
//!
//! By default it runs on the project's credits ([`Mode::Hosted`]), signed in
//! to the project's account: the same Messages API through the project's
//! service, which reserves the credits before each call
//! ([`crate::hosted_account`]). Free and without an account, from
//! Preferences → "Avançado": the person's own key (Anthropic, `OpenAI`,
//! `OpenRouter`), which goes straight to the provider and never through the
//! project, or a model on their machine (Ollama).
//!
//! The panel opens with the window and is drawn as a chat
//! ([`crate::assistant_chat`]). Each request becomes one undo step. The
//! telemetry (`assistant_session`) carries numbers only, behind the same
//! switch as the rest of the telemetry.

use eframe::egui::{self, Key, KeyboardShortcut, Margin, Modifiers, RichText, Stroke};
use newera_agent::anthropic::{Anthropic, HOSTED_BASE_URL};
use newera_agent::openai::{OpenAiCompatible, Preset};
use newera_agent::{Config, Effort, Event, Finish, Prices, Session, Wire};

use crate::app::NewEraApp;
use crate::assistant_chat::{self as chat, Work};
use crate::assistant_run::{Done, Shared};
use crate::hosted::Trouble;
use crate::hosted_account::{Fresh, Happened};
use crate::icon;

/// Spending cap per request, when the model's price is known: it protects the
/// person's own money from a loop that does not end.
const CAP_PER_REQUEST_USD: f64 = 2.0;

/// On credits the service reserves each call's worst case before it goes out
/// and refuses what the balance does not cover: the cap above is not the
/// person's money to protect. This only keeps the session's own arithmetic
/// finite.
const HOSTED_CAP_USD: f64 = 1_000_000.0;

/// How long after it ends a session can still be "undone" before it goes to
/// the count.
const UNDO_WINDOW_SECS: u64 = 600;

/// What a request usually costs on credits, for the mode chip. The service's
/// price table lists renders only, so these come from the stage-0 benchmark
/// (Haiku 5.5 at medium effort, Opus 5.5 at low effort) at the hosted rate of
/// a hundred credits to the dollar: an average, not a quote.
const TYPICAL_CREDITS: u32 = 3;
const TYPICAL_CREDITS_THINKING: u32 = 42;

/// Who answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub(crate) enum Mode {
    /// Not chosen: a settings file from before the credits. Read as
    /// [`Mode::Hosted`].
    #[default]
    Unset,
    Anthropic,
    OpenAi,
    OpenRouter,
    /// A model running on the person's machine.
    Ollama,
    /// The project's own credits, signed in to its account.
    Hosted,
}

impl Mode {
    const CHOICES: [Self; 4] = [
        Self::Anthropic,
        Self::OpenAi,
        Self::OpenRouter,
        Self::Ollama,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Unset | Self::Hosted => "3D New Era",
            Self::Anthropic => "Anthropic (Claude)",
            Self::OpenAi => "OpenAI",
            Self::OpenRouter => "OpenRouter",
            Self::Ollama => "Ollama",
        }
    }

    /// The provider's name in the telemetry and in the kept key.
    fn provider(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
            Self::OpenRouter => "openrouter",
            Self::Ollama => "ollama",
            Self::Unset | Self::Hosted => "newera-hosted",
        }
    }

    /// How the telemetry counts who paid: the person's key, their machine,
    /// or the project's credits.
    fn paid_by(self) -> &'static str {
        match self {
            Self::Ollama => "local",
            Self::Unset | Self::Hosted => "hosted",
            Self::Anthropic | Self::OpenAi | Self::OpenRouter => "byok",
        }
    }

    fn needs_key(self) -> bool {
        matches!(self, Self::Anthropic | Self::OpenAi | Self::OpenRouter)
    }

    /// The model used when none is typed: every provider has one, so a
    /// request never stops to ask.
    fn default_model(self) -> &'static str {
        match self {
            Self::Unset | Self::Anthropic | Self::Hosted => "claude-haiku-5-5",
            Self::OpenAi => "gpt-5-mini",
            Self::OpenRouter => "anthropic/claude-haiku-5-5",
            Self::Ollama => "qwen3:8b",
        }
    }
}

/// What is kept between one run and the next (not the key, which has a place
/// of its own: [`crate::assistant_keys`]). Whether the panel is open is not
/// kept: it opens with every launch.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Settings {
    #[serde(default)]
    mode: Mode,
    #[serde(default)]
    model: String,
    /// "Think more": Opus 5.5 instead of Haiku 5.5, when the person leaves the
    /// model blank.
    #[serde(default)]
    think_more: bool,
    /// Another address for Ollama (another port, another machine).
    #[serde(default)]
    ollama_url: String,
}

impl Settings {
    /// Who answers: the credits unless the person chose otherwise.
    fn mode(&self) -> Mode {
        match self.mode {
            Mode::Unset => Mode::Hosted,
            mode => mode,
        }
    }

    /// The model, and the default stage 0 chose (A7) when none is typed:
    /// Haiku 5.5 passed 95% of the benchmark at about US$ 0.02 a request;
    /// Opus 5.5 passed 99% at about eight times that. On credits there is no
    /// box: "think more" alone chooses. Another provider with nothing typed
    /// gets its own default.
    fn model(&self) -> String {
        let typed = self.model.trim();
        let mode = self.mode();
        if mode == Mode::Hosted || (typed.is_empty() && mode == Mode::Anthropic) {
            return if self.think_more {
                "claude-opus-5-5"
            } else {
                "claude-haiku-5-5"
            }
            .to_owned();
        }
        if typed.is_empty() {
            return mode.default_model().to_owned();
        }
        typed.to_owned()
    }

    /// Haiku at medium effort and Opus at low were the best of each in the
    /// benchmark; any other model typed by hand gets medium.
    fn effort(&self) -> Effort {
        if self.model() == "claude-opus-5-5" {
            Effort::Low
        } else {
            Effort::Medium
        }
    }
}

/// One line of the conversation, as the panel draws it.
#[derive(Debug, Clone, PartialEq)]
enum Line {
    You(String),
    Said(String),
    /// The tools one request called, as one row.
    Work(Work),
    /// How a request ended, when it did not end well.
    Note(String),
    /// Why a request could not go (no key, signed out). Dropped as soon as a
    /// request goes, so it never sits above one that is running.
    Setup(String),
}

/// What the telemetry carries about a session, held back to learn whether the
/// person undid it all.
#[derive(Debug, Clone, PartialEq)]
struct Counted {
    mode: &'static str,
    provider: &'static str,
    model: String,
    steps: u32,
    usage: newera_agent::Usage,
    cost_micro: u64,
    result: &'static str,
    undone: bool,
    undo_depth: usize,
    variant: usize,
    since: web_time::Instant,
}

/// The panel and the conversation in progress.
#[derive(Default)]
pub(crate) struct Assistant {
    pub(crate) open: bool,
    key_input: String,
    key_note: Option<String>,
    prompt: String,
    lines: Vec<Line>,
    session: Option<Session>,
    /// The model of the kept session: switching models starts another
    /// conversation.
    session_model: String,
    live: Option<Shared>,
    spent_micro: u64,
    priced: bool,
    pending: Option<Counted>,
    /// The project's account, for the credits.
    account: crate::hosted_account::Account,
    /// The credits panel is open.
    credits_open: bool,
    /// A request on credits waits for the access token to be renewed.
    queued: bool,
    /// The request sent last, to send again after a renewed session.
    last_request: String,
    /// A refused session was renewed once for this request already.
    renewed: bool,
    /// The balance when the service last refused a request for want of
    /// credits: the "out of credits" card stays until the balance grows.
    out_at: Option<i64>,
    /// A request was refused for want of credits and the balance after it
    /// is still on its way: the card shows meanwhile.
    refused_at: Option<web_time::Instant>,
}

impl std::fmt::Debug for Assistant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Assistant")
            .field("open", &self.open)
            .field("lines", &self.lines.len())
            .field("running", &self.live.is_some())
            .finish_non_exhaustive()
    }
}

impl Assistant {
    /// The assistant as the window opens: its panel open, on every launch.
    /// Closing it lasts for the run, since nothing keeps it. The tests that
    /// drive the whole window were written for the layout without it, so a
    /// test build starts closed and a test that wants the panel opens it.
    pub(crate) fn at_launch() -> Self {
        Self {
            open: !cfg!(test),
            ..Self::default()
        }
    }

    fn running(&self) -> bool {
        self.live.is_some() || self.queued
    }

    /// A request goes: what was said about an attempt that could not go is
    /// dropped, and the request gets its row of work.
    fn begin(&mut self, request: String) {
        self.lines.retain(|l| !matches!(l, Line::Setup(_)));
        self.lines.push(Line::You(request));
        self.lines.push(Line::Work(Work::default()));
    }

    /// Why the request typed in could not go. One such line at a time.
    fn cannot(&mut self, why: impl Into<String>) {
        self.lines.retain(|l| !matches!(l, Line::Setup(_)));
        self.lines.push(Line::Setup(why.into()));
    }

    /// The row of work of the request in progress, or of the last one.
    fn work(&mut self) -> Option<&mut Work> {
        self.lines.iter_mut().rev().find_map(|l| match l {
            Line::Work(w) => Some(w),
            _ => None,
        })
    }

    /// One thing the running session reported.
    fn heard(&mut self, event: Event) {
        match event {
            Event::Text(text) => {
                let text = text.trim();
                if !text.is_empty() {
                    self.lines.push(Line::Said(text.to_owned()));
                }
            }
            Event::ToolCalled { name, .. } => {
                if let Some(w) = self.work() {
                    w.called(name);
                }
            }
            Event::ToolDone { name, ok, .. } => {
                if let Some(w) = self.work() {
                    w.answered(name, ok);
                }
            }
            Event::Call(call) => self.spent_micro += call.cost_micro,
        }
    }

    /// Whether the account is out of credits: nothing left, or a request
    /// refused for want of them and no more since.
    fn out_of_credits(&self) -> bool {
        let balance = self.account.balance.map(|b| b.credits);
        balance.is_some_and(|b| b <= 0)
            || self.refused_at.is_some()
            || self
                .out_at
                .is_some_and(|at| balance.is_none_or(|b| b <= at))
    }

    fn new_conversation(&mut self) {
        self.lines.clear();
        self.session = None;
        self.spent_micro = 0;
    }
}

/// The assistant's button, at the right end of the tool bar, in the accent
/// colour: the one thing there that is not a drawing tool, and the way into
/// the editor's AI. It opens and closes the panel; on a narrow window it is
/// the wand alone, its name still there for a screen reader and a hover.
pub(crate) fn call_to_action(app: &mut NewEraApp, ui: &mut egui::Ui, narrow: bool) {
    let t = crate::theme::of(ui.visuals());
    let on = app.assistant.open;
    let words = crate::i18n::tr("Assistente IA");
    let ink = if t.dark { t.deep } else { t.raised };
    let label = if narrow {
        RichText::new(icon::MAGIC_WAND).size(17.0).color(ink)
    } else {
        RichText::new(format!("{} {}", icon::MAGIC_WAND, words)).color(ink)
    };
    let fill = if app.assistant.running() {
        t.accent_strong
    } else {
        t.accent
    };
    let response = ui.add(
        egui::Button::new(label)
            .fill(fill)
            .stroke(if on {
                Stroke::new(1.5, t.ink)
            } else {
                Stroke::NONE
            })
            .corner_radius(egui::CornerRadius::same(7)),
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, words));
    if response
        .on_hover_text(crate::i18n::tr(
            "Assistente de IA: peça em texto e ele desenha",
        ))
        .clicked()
    {
        app.assistant.open = !app.assistant.open;
    }
}

/// The out-of-credits card follows the balance: the first balance read after
/// a refusal sets the mark (the one held before the request may be long
/// spent), and credits bought past it take the card away.
fn follow_balance(a: &mut Assistant) {
    if let Some(refused) = a.refused_at
        && a.account.balance_seen().is_some_and(|seen| seen >= refused)
    {
        a.out_at = Some(a.account.balance.map_or(0, |b| b.credits));
        a.refused_at = None;
    }
    if let (Some(at), Some(b)) = (a.out_at, a.account.balance)
        && b.credits > at
    {
        a.out_at = None;
    }
}

/// What happened since the last frame: it arrives from the session and goes
/// into the conversation, and the count goes out when it is time. Runs whether
/// the panel is open or not.
pub(crate) fn tick(app: &mut NewEraApp, ctx: &egui::Context) {
    // A settings file from before the credits chose nobody: the credits.
    if app.settings.assistant.mode == Mode::Unset {
        app.settings.assistant.mode = Mode::Hosted;
    }
    let mode = app.settings.assistant.mode();
    let a = &mut app.assistant;
    // The balance stays fresh while it is on screen: in the panel's header
    // on credits, and in the credits panel.
    let watching = (a.open && mode == Mode::Hosted) || a.credits_open;
    match a.account.tick(ctx, watching) {
        Some(Happened::SignedIn) => {
            app.settings.assistant.mode = Mode::Hosted;
            // Another account, or the same one again: no card carried over.
            a.out_at = None;
            a.refused_at = None;
        }
        Some(Happened::SignedOut) => {
            a.out_at = None;
            a.refused_at = None;
            if a.queued {
                a.queued = false;
                a.cannot(crate::i18n::tr(
                    "A sessão terminou. Entre de novo com a sua conta.",
                ));
            }
        }
        None => {}
    }
    follow_balance(a);
    if a.queued && a.live.is_none() {
        send(app, ctx);
    }
    let a = &mut app.assistant;
    if let Some(live) = &a.live {
        let (events, done) = {
            let mut l = live
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            (std::mem::take(&mut l.events), l.done.take())
        };
        for event in events {
            a.heard(event);
        }
        if let Some(done) = done {
            a.live = None;
            finished(app, done);
        }
    }
    let a = &mut app.assistant;
    if let Some(p) = &mut a.pending {
        let doc = app.document.read();
        if doc.active_variant() == p.variant && doc.undo_depth() < p.undo_depth {
            p.undone = true;
        }
        let old = p.since.elapsed().as_secs() > UNDO_WINDOW_SECS;
        drop(doc);
        if old {
            flush(a);
        }
    }
}

fn result_name(finish: &Finish) -> &'static str {
    match finish {
        Finish::Done => "done",
        Finish::Stopped => "stopped",
        Finish::StepLimit | Finish::MaxTokens => "limit",
        Finish::Refused => "refused",
        Finish::Budget => "budget",
        Finish::Error(_) => "error",
    }
}

fn finished(app: &mut NewEraApp, done: Done) {
    let a = &mut app.assistant;
    if let Some(w) = a.work() {
        w.finish();
    }
    let report = done.session.report();
    // The count is per request; the session may carry the conversation before it.
    let (steps, usage, cost_micro) = done.session.this_request();
    let note = match &done.finish {
        Finish::Done => None,
        Finish::Stopped => {
            Some(crate::i18n::tr("Parado. O que já foi feito volta com um Ctrl+Z.").to_owned())
        }
        Finish::StepLimit => {
            Some(crate::i18n::tr("Parei no limite de passos deste pedido.").to_owned())
        }
        Finish::MaxTokens => {
            Some(crate::i18n::tr("A resposta passou do tamanho máximo.").to_owned())
        }
        Finish::Refused => Some(crate::i18n::tr("O provedor recusou o pedido.").to_owned()),
        Finish::Budget => {
            Some(crate::i18n::tr("Parei antes de passar do teto de gasto deste pedido.").to_owned())
        }
        Finish::Error(why) => Some(crate::i18n::fill("Erro do provedor: {}", &[why])),
    };
    let mode = app.settings.assistant.mode();
    let trouble = match &done.finish {
        Finish::Error(why) if mode == Mode::Hosted => crate::hosted::trouble(why),
        _ => None,
    };
    let note = match trouble {
        Some(trouble) => hosted_note(a, trouble, steps),
        None => note,
    };
    if let Some(note) = note {
        a.lines.push(Line::Note(note));
    }
    if mode == Mode::Hosted {
        // What the request spent comes off the balance on the service.
        a.account.stale_balance();
        // The one renewal is per refusal: any other ending starts over.
        if trouble != Some(Trouble::SignIn) {
            a.renewed = false;
        }
    }
    // A finished conversation keeps the session for the next request; an error
    // starts another, because the history may have been left half done.
    a.pending = Some(Counted {
        mode: mode.paid_by(),
        provider: mode.provider(),
        model: report.model.clone(),
        steps,
        usage,
        cost_micro,
        result: result_name(&done.finish),
        undone: false,
        undo_depth: done.undo_depth,
        variant: done.variant,
        since: web_time::Instant::now(),
    });
    a.priced = report.priced;
    // A call that went out and never came back may have been billed: it goes
    // into the cost shown, at its worst case. Only this request's: a kept
    // session carries the earlier ones, already counted.
    a.spent_micro += done.session.unconfirmed_this_request();
    a.session = matches!(done.finish, Finish::Done).then_some(done.session);
}

/// What to say when a request on credits was refused, and what to do about
/// it. A refused session is renewed once: when nothing had run yet, the same
/// request goes again by itself.
fn hosted_note(a: &mut Assistant, trouble: Trouble, steps: u32) -> Option<String> {
    let said = match trouble {
        Trouble::NoCredits => {
            // The card with the ways to buy says the rest; its mark comes
            // from the balance read after this refusal.
            a.out_at = None;
            a.refused_at = Some(web_time::Instant::now());
            a.account.read_credits_soon();
            crate::i18n::tr("Sem créditos para este pedido.")
        }
        Trouble::Off => crate::i18n::tr(
            "O assistente hospedado está desligado agora. Use a sua própria chave enquanto isso.",
        ),
        Trouble::Cap => crate::i18n::tr(
            "O assistente hospedado chegou ao limite de hoje. Tente amanhã, ou use a sua própria chave.",
        ),
        Trouble::SignIn if !a.renewed => {
            a.renewed = true;
            a.account.expire_access();
            if steps == 0 {
                // Nothing ran: the same request goes again, as if never sent.
                if matches!(a.lines.last(), Some(Line::Work(w)) if w.steps.is_empty()) {
                    a.lines.pop();
                }
                if matches!(a.lines.last(), Some(Line::You(_))) {
                    a.lines.pop();
                }
                a.prompt = std::mem::take(&mut a.last_request);
                a.queued = true;
                return None;
            }
            crate::i18n::tr(
                "A sessão foi renovada no meio do pedido. Envie de novo para continuar.",
            )
        }
        Trouble::SignIn => {
            a.renewed = false;
            a.account.refused();
            crate::i18n::tr("A sessão terminou. Entre de novo com a sua conta.")
        }
    };
    Some(said.to_owned())
}

/// Sends the count held back.
fn flush(a: &mut Assistant) {
    if let Some(c) = a.pending.take() {
        count_session(&c);
    }
}

fn count_session(c: &Counted) {
    if cfg!(test) {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    newera_telemetry::analytics::assistant_session(
        &newera_telemetry::analytics::AssistantSession {
            mode: c.mode,
            provider: c.provider,
            model: c.model.clone(),
            steps: c.steps,
            input_tokens: c.usage.input,
            cache_read_tokens: c.usage.cache_read,
            cache_write_tokens: c.usage.cache_write,
            output_tokens: c.usage.output,
            cost_micro: c.cost_micro,
            result: c.result,
            undone: c.undone,
        },
    );
    #[cfg(target_arch = "wasm32")]
    gtag(
        "assistant_session",
        &[
            ("mode", c.mode.to_owned()),
            ("provider", c.provider.to_owned()),
            ("model", c.model.clone()),
            ("steps", c.steps.to_string()),
            ("input_tokens", c.usage.input.to_string()),
            ("cache_read_tokens", c.usage.cache_read.to_string()),
            ("cache_write_tokens", c.usage.cache_write.to_string()),
            ("output_tokens", c.usage.output.to_string()),
            ("cost_micro", c.cost_micro.to_string()),
            ("result", c.result.to_owned()),
            ("undone", if c.undone { "1" } else { "0" }.to_owned()),
        ],
    );
}

/// An event through the Google tag the editor's page already loads, like the
/// rest of the count on the web: without the tag (blocked, or counting
/// refused), nothing leaves.
#[cfg(target_arch = "wasm32")]
fn gtag(event: &str, params: &[(&str, String)]) {
    use wasm_bindgen::JsCast as _;
    let tag = js_sys::Reflect::get(&js_sys::global(), &"gtag".into()).ok();
    if let Some(tag) = tag.as_ref().and_then(|g| g.dyn_ref::<js_sys::Function>()) {
        let object = js_sys::Object::new();
        for (k, v) in params {
            let _ = js_sys::Reflect::set(&object, &(*k).into(), &v.as_str().into());
        }
        let _ = tag.call3(
            &wasm_bindgen::JsValue::NULL,
            &"event".into(),
            &event.into(),
            &object,
        );
    }
}

/// What the panel asked of the window, done once it is drawn.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Asked {
    /// Send the request typed in.
    send: bool,
    /// Open Preferences, where the person's own key is set.
    settings: bool,
    /// Open the panel that connects the person's own AI over MCP.
    connect_ai: bool,
}

/// The panel: beside the plan on a wide screen, over everything on a narrow one.
pub(crate) fn show(app: &mut NewEraApp, ui: &mut egui::Ui, narrow: bool) {
    if !app.assistant.open {
        return;
    }
    let ctx = ui.ctx().clone();
    let t = crate::theme::of(ui.visuals());
    let a = &mut app.assistant;
    let s = &mut app.settings.assistant;
    let mut asked = Asked::default();
    if narrow {
        let room = ctx.content_rect();
        egui::Window::new(crate::i18n::tr("Assistente"))
            .id(egui::Id::unique("assistant_window"))
            .title_bar(false)
            .resizable(true)
            .default_size(egui::vec2(
                (room.width() - 16.0).min(360.0),
                (room.height() - 120.0).clamp(240.0, 560.0),
            ))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-8.0, -64.0))
            .frame(
                egui::Frame::window(&ctx.global_style())
                    .fill(t.chat)
                    .inner_margin(0),
            )
            .show(&ctx, |ui| asked = panel(ui, a, s));
    } else {
        egui::Panel::right("assistant")
            .resizable(true)
            .default_size(360.0)
            .min_size(290.0)
            .frame(egui::Frame::new().fill(t.chat))
            .show(ui, |ui| asked = panel(ui, a, s));
    }
    credits_window(a, &ctx);
    if asked.settings {
        app.preferences = true;
    }
    if asked.connect_ai {
        app.dialog = Some(crate::dialogs::Dialog::ConnectAi { client: 0 });
    }
    if asked.send {
        send(app, &ctx);
    }
}

/// Everything inside the panel: the header and the account on top, the
/// composer pinned at the bottom, the conversation in between.
fn panel(ui: &mut egui::Ui, a: &mut Assistant, s: &mut Settings) -> Asked {
    let t = crate::theme::of(ui.visuals());
    let mut asked = Asked::default();
    egui::Panel::top("assistant_head")
        .frame(egui::Frame::new().fill(t.chat).inner_margin(Margin {
            left: 12,
            right: 10,
            top: 10,
            bottom: 8,
        }))
        .show_separator_line(false)
        .show(ui, |ui| {
            header(ui, a, &mut asked);
            account(ui, a, s);
        });
    egui::Panel::bottom("assistant_composer")
        .frame(
            egui::Frame::new()
                .fill(t.chat)
                .inner_margin(Margin::symmetric(10, 10)),
        )
        .show_separator_line(false)
        .show(ui, |ui| composer(ui, a, s, &mut asked));
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(t.chat)
                .inner_margin(Margin::symmetric(12, 0)),
        )
        .show(ui, |ui| conversation(ui, a, &mut asked));
    asked
}

fn header(ui: &mut egui::Ui, a: &mut Assistant, asked: &mut Asked) {
    let t = crate::theme::of(ui.visuals());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(icon::SPARKLE).size(16.0).color(t.accent));
        ui.label(
            RichText::new(crate::i18n::tr("Assistente"))
                .strong()
                .size(15.0)
                .color(t.ink),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let quiet = |text: &'static str| {
                egui::Button::new(RichText::new(text).size(15.0).color(t.ink_dim)).frame(false)
            };
            if ui
                .add(quiet(icon::X))
                .named(crate::i18n::tr("Fechar"))
                .clicked()
            {
                a.open = false;
            }
            if ui
                .add(quiet(icon::SLIDERS_HORIZONTAL))
                .named(crate::i18n::tr("Preferências"))
                .clicked()
            {
                asked.settings = true;
            }
            if !a.lines.is_empty()
                && !a.running()
                && ui
                    .add(quiet(icon::PLUS))
                    .named(crate::i18n::tr("Nova conversa"))
                    .clicked()
            {
                a.new_conversation();
            }
        });
    });
    ui.add_space(4.0);
}

/// An icon-only control's name, for screen readers and as its tooltip.
trait Named {
    fn named(self, words: &str) -> Self;
}

impl Named for egui::Response {
    fn named(self, words: &str) -> Self {
        let enabled = self.enabled();
        self.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, words));
        self.on_hover_text(words)
    }
}

/// Under the title: the account on credits — the sign-in, or the balance and
/// the ways to buy more. On the person's own key, one quiet line.
fn account(ui: &mut egui::Ui, a: &mut Assistant, s: &mut Settings) {
    let t = crate::theme::of(ui.visuals());
    let ctx = ui.ctx().clone();
    let mode = s.mode();
    if mode != Mode::Hosted {
        ui.horizontal_wrapped(|ui| {
            let who = if mode == Mode::Ollama {
                crate::i18n::fill("Modelo local: {}", &[&s.model()])
            } else {
                crate::i18n::fill("Sua chave: {}", &[&mode.label()])
            };
            ui.label(RichText::new(who).small().color(t.ink_dim));
            // A request keeps the provider it started with.
            if ui
                .add_enabled(
                    !a.running(),
                    egui::Link::new(
                        RichText::new(crate::i18n::tr("Usar créditos do 3D New Era")).small(),
                    ),
                )
                .clicked()
            {
                s.mode = Mode::Hosted;
            }
        });
        return;
    }
    if a.account.signed_in() {
        signed_in(ui, a);
    } else if a.account.signing_in() {
        chat::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(13.0).color(t.accent));
                ui.label(crate::i18n::tr("Esperando a entrada no navegador…"));
            });
            ui.horizontal(|ui| {
                if let Some(url) = &a.account.sign_in_url {
                    ui.hyperlink_to(crate::i18n::tr("Abrir a página de entrada"), url);
                }
                if ui.button(crate::i18n::tr("Cancelar")).clicked() {
                    a.account.cancel_sign_in();
                }
            });
        });
    } else {
        a.account.prepare(&ctx);
        chat::card(ui, |ui| {
            ui.label(
                RichText::new(crate::i18n::fill(
                    "Entre e ganhe {} fotos grátis na nuvem",
                    &[&crate::hosted::FREE_CLOUD_PHOTOS],
                ))
                .strong()
                .size(14.0)
                .color(t.ink),
            );
            ui.label(
                RichText::new(crate::i18n::tr(
                    "O assistente funciona com créditos: assine o Pro ou compre um pacote quando precisar.",
                ))
                .small()
                .color(t.ink_dim),
            );
            ui.add_space(4.0);
            let enter = format!("{}  {}", icon::SIGN_IN, crate::i18n::tr("Entrar"));
            if chat::accent_button(ui, &enter).clicked() {
                a.account.sign_in(&ctx);
            }
        });
    }
    if let Some(note) = &a.account.note {
        ui.label(RichText::new(note).small().color(t.warn));
    }
}

/// Signed in: the balance as a pill, the free photos, the ways to buy, and
/// the code that ties a payment made with another email to this account.
fn signed_in(ui: &mut egui::Ui, a: &mut Assistant) {
    let t = crate::theme::of(ui.visuals());
    let ctx = ui.ctx().clone();
    let comma = crate::i18n::decimal_comma();
    let credits = a.account.credits.clone();
    let balance = a.account.balance;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let pill = match balance {
            Some(b) => crate::i18n::fill(
                "{} créditos",
                &[&crate::hosted::thousands(b.credits, comma)],
            ),
            None => crate::i18n::tr("Saldo: …").to_owned(),
        };
        egui::Frame::new()
            .fill(t.accent_soft)
            .corner_radius(12)
            .inner_margin(Margin::symmetric(9, 3))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("{}  {pill}", icon::COINS))
                        .color(t.ink)
                        .strong(),
                );
            });
        if let Some(free) = credits.as_ref().and_then(|c| c.free_photos) {
            ui.label(
                RichText::new(crate::i18n::fill(
                    "{} de {} fotos grátis",
                    &[&free.left(), &free.quota],
                ))
                .small()
                .color(t.ink_dim),
            );
        }
        if ui
            .link(RichText::new(crate::i18n::tr("Extrato")).small())
            .on_hover_text(crate::i18n::tr("Saldo, extrato e preços"))
            .clicked()
        {
            a.credits_open = true;
            a.account.want_credits();
        }
    });
    // A cloud render says its price before it runs.
    if let Some(price) = credits
        .as_ref()
        .and_then(crate::hosted::Credits::photo_price)
    {
        ui.label(
            RichText::new(crate::i18n::fill(
                "Foto na nuvem, depois das grátis: {} créditos",
                &[&price],
            ))
            .small()
            .color(t.ink_faint),
        );
    }
    let buy = credits.as_ref().map(|c| c.buy.clone()).unwrap_or_default();
    ui.add_space(4.0);
    if a.out_of_credits() {
        out_of_credits(ui, &buy);
    } else {
        ui.horizontal_wrapped(|ui| {
            if chat::accent_button(ui, crate::i18n::tr("Assinar Pro")).clicked() {
                ctx.open_url(egui::OpenUrl::new_tab(buy.membership_url()));
            }
            if chat::quiet_button(ui, crate::i18n::tr("Comprar créditos")).clicked() {
                ctx.open_url(egui::OpenUrl::new_tab(buy.extras_url()));
            }
        });
    }
    link_code(ui, &buy);
    if balance.is_some_and(|b| !b.enabled) {
        ui.label(
            RichText::new(crate::i18n::tr(
                "O assistente hospedado está desligado agora. Use a sua própria chave enquanto isso.",
            ))
            .small()
            .color(t.warn),
        );
    }
}

/// The card when the credits ran out: Pro and the credit packs, with prices.
fn out_of_credits(ui: &mut egui::Ui, buy: &crate::hosted::Buy) {
    let t = crate::theme::of(ui.visuals());
    let ctx = ui.ctx().clone();
    let comma = crate::i18n::decimal_comma();
    chat::card(ui, |ui| {
        ui.label(
            RichText::new(crate::i18n::tr("Seus créditos acabaram"))
                .strong()
                .size(14.0)
                .color(t.ink),
        );
        ui.label(
            RichText::new(crate::i18n::tr(
                "Assine o Pro ou compre um pacote para continuar. Os créditos entram assim que o pagamento é confirmado.",
            ))
            .small()
            .color(t.ink_dim),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for m in buy.memberships() {
                let usd = crate::hosted::usd_text(m.usd, comma);
                let text = match m.period.as_str() {
                    "year" => crate::i18n::fill("Pro · US$ {}/ano", &[&usd]),
                    "month" => crate::i18n::fill("Pro · US$ {}/mês", &[&usd]),
                    _ => crate::i18n::fill("Pro · US$ {}", &[&usd]),
                };
                if chat::accent_button(ui, &text).clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(buy.membership_url()));
                }
            }
            for p in buy.packages() {
                let text = crate::i18n::fill(
                    "{} créditos · US$ {}",
                    &[
                        &crate::hosted::thousands(p.credits, comma),
                        &crate::hosted::usd_text(p.usd, comma),
                    ],
                );
                if chat::quiet_button(ui, &text).clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(buy.extras_url()));
                }
            }
        });
    });
}

/// The account's link code, to copy, and what it is for.
fn link_code(ui: &mut egui::Ui, buy: &crate::hosted::Buy) {
    if buy.link_code.is_empty() {
        return;
    }
    let t = crate::theme::of(ui.visuals());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(
            RichText::new(crate::i18n::tr("Código da conta"))
                .small()
                .color(t.ink_dim),
        );
        ui.label(RichText::new(&buy.link_code).monospace().color(t.ink));
        if ui
            .add(egui::Button::new(RichText::new(icon::COPY).color(t.ink_dim)).frame(false))
            .named(crate::i18n::tr("Copiar"))
            .clicked()
        {
            ui.ctx().copy_text(buy.link_code.clone());
        }
    });
    ui.label(
        RichText::new(crate::i18n::tr(
            "Vai pagar com outro e-mail? Cole este código na nota do Buy Me a Coffee.",
        ))
        .small()
        .color(t.ink_faint),
    );
}

/// The conversation, top to bottom, scrolling to the end by itself.
fn conversation(ui: &mut egui::Ui, a: &mut Assistant, asked: &mut Asked) {
    let t = crate::theme::of(ui.visuals());
    egui::ScrollArea::vertical()
        .id_salt("assistant_chat")
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.add_space(6.0);
            if a.lines.is_empty() {
                empty(ui, a, asked);
            }
            let running = a.running();
            for line in &mut a.lines {
                match line {
                    Line::You(text) => {
                        ui.add_space(8.0);
                        chat::you(ui, text);
                    }
                    Line::Said(text) => {
                        ui.add_space(4.0);
                        chat::said(ui, text);
                    }
                    Line::Work(w) => {
                        ui.add_space(6.0);
                        chat::work(ui, w, running);
                    }
                    Line::Note(text) => {
                        ui.add_space(4.0);
                        chat::note(ui, text, t.warn);
                    }
                    // What stopped a request from going says nothing while
                    // another one runs.
                    Line::Setup(text) if !running => {
                        ui.add_space(4.0);
                        chat::note(ui, text, t.warn);
                    }
                    Line::Setup(_) => {}
                }
            }
            ui.add_space(8.0);
        });
}

/// Requests to start from, each a click away.
fn ideas() -> [&'static str; 4] {
    [
        crate::i18n::tr("Mobiliar um quarto 4×5 m"),
        crate::i18n::tr("Corrigir móveis virados para a parede"),
        crate::i18n::tr("Gerar uma foto da sala"),
        crate::i18n::tr("Iluminar melhor a cozinha"),
    ]
}

/// Before the first request: what it does, and requests to start from.
fn empty(ui: &mut egui::Ui, a: &mut Assistant, asked: &mut Asked) {
    let t = crate::theme::of(ui.visuals());
    ui.add_space(10.0);
    ui.label(
        RichText::new(crate::i18n::tr("O que vamos fazer no projeto?"))
            .size(17.0)
            .strong()
            .color(t.ink),
    );
    ui.add(
        egui::Label::new(
            RichText::new(crate::i18n::tr(
                "Peça em palavras: o assistente desenha, mobilia e gera imagens no projeto aberto. Cada pedido se desfaz com um Ctrl+Z.",
            ))
            .color(t.ink_dim),
        )
        .wrap(),
    );
    ui.add_space(6.0);
    ui.add(
        egui::Label::new(
            RichText::new(crate::i18n::tr(
                "O 3D New Era AI é grátis e aberto. O assistente com créditos é o que paga o desenvolvimento: cada pedido ajuda o projeto a seguir.",
            ))
            .small()
            .color(t.ink_dim),
        )
        .wrap(),
    );
    ui.add_space(8.0);
    // People arrive with Claude, ChatGPT or Codex already open and do not
    // see that it can draw here too, for free: this says so before anything
    // else is asked of them.
    let own_ai = egui::Button::new(
        RichText::new(format!(
            "{}  {}",
            icon::ROBOT,
            crate::i18n::tr("Usar a IA que você já tem (Claude, ChatGPT, Codex…)")
        ))
        .strong()
        .color(t.ink),
    )
    .fill(t.card)
    .stroke(Stroke::new(1.0, t.accent))
    .corner_radius(10)
    .min_size(egui::vec2(ui.available_width(), 34.0));
    if ui
        .add(own_ai)
        .on_hover_text(crate::i18n::tr(
            "De graça, pelo MCP: a sua IA desenha neste projeto e você vê cada mudança.",
        ))
        .clicked()
    {
        asked.connect_ai = true;
    }
    ui.add_space(10.0);
    for idea in ideas() {
        if chat::chip(ui, format!("{}  {idea}", icon::SPARKLE)).clicked() {
            idea.clone_into(&mut a.prompt);
            asked.send = true;
        }
        ui.add_space(2.0);
    }
}

/// The box at the bottom: Enter sends, Shift+Enter breaks the line; the mode
/// and its cost beside the send button.
fn composer(ui: &mut egui::Ui, a: &mut Assistant, s: &mut Settings, asked: &mut Asked) {
    let t = crate::theme::of(ui.visuals());
    let running = a.running();
    let id = egui::Id::unique("assistant_prompt");
    let focused = ui.memory(|m| m.has_focus(id));
    // Taken before the box reads it, so it never becomes a new line.
    let enter = focused
        && ui.input_mut(|i| {
            !i.modifiers.shift && !i.modifiers.alt && i.consume_key(Modifiers::NONE, Key::Enter)
        });
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(
            1.0,
            if focused { t.accent } else { t.rule_strong },
        ))
        .corner_radius(12)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.add_enabled(
                !running,
                egui::TextEdit::multiline(&mut a.prompt)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))
                    .hint_text(crate::i18n::tr("O que fazer no projeto?")),
            );
            ui.horizontal(|ui| {
                mode_chip(ui, s, asked);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if running {
                        let stop = ui.add(
                            egui::Button::new(
                                RichText::new(format!(
                                    "{}  {}",
                                    icon::STOP,
                                    crate::i18n::tr("Parar")
                                ))
                                .color(t.ink),
                            )
                            .stroke(Stroke::new(1.0, t.rule_strong))
                            .corner_radius(8),
                        );
                        if stop.clicked() {
                            // A request still waiting for its session never goes.
                            a.queued = false;
                            if let Some(live) = &a.live {
                                live.lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                                    .stop = true;
                            }
                        }
                    } else {
                        let ready = !a.prompt.trim().is_empty();
                        let send = ui
                            .add_enabled(
                                ready,
                                egui::Button::new(
                                    RichText::new(icon::PAPER_PLANE_RIGHT)
                                        .size(15.0)
                                        .color(if t.dark { t.deep } else { t.raised }),
                                )
                                .fill(t.accent)
                                .corner_radius(8)
                                .min_size(egui::vec2(32.0, 28.0)),
                            )
                            .named(crate::i18n::tr("Enviar"));
                        if send.clicked() {
                            asked.send = true;
                        }
                    }
                });
            });
        });
    if enter && !running && !a.prompt.trim().is_empty() {
        asked.send = true;
    }
    // On the person's own key, what it has cost so far, as far as it is
    // known. On credits the balance above says it.
    let cost = if s.mode() == Mode::Hosted {
        String::new()
    } else if a.priced || a.spent_micro > 0 {
        crate::i18n::fill(
            "Custo estimado desta conversa: US$ {}",
            &[&format!("{:.4}", newera_agent::pricing::usd(a.spent_micro))],
        )
    } else if a.lines.is_empty() {
        String::new()
    } else {
        crate::i18n::tr("Custo: o que o seu provedor cobrar (modelo sem preço na tabela).")
            .to_owned()
    };
    if !cost.is_empty() {
        ui.label(RichText::new(cost).small().color(t.ink_faint));
    }
}

/// The two ways to answer and what each costs, on credits: Haiku, or Opus
/// to think more. On the person's own key, which provider and model, a click
/// from Preferences.
fn mode_chip(ui: &mut egui::Ui, s: &mut Settings, asked: &mut Asked) {
    let mode = s.mode();
    let says = |think: bool| match (mode, think) {
        (Mode::Hosted, false) => crate::i18n::fill("Padrão · ~{} créditos", &[&TYPICAL_CREDITS]),
        (Mode::Hosted, true) => {
            crate::i18n::fill("Pensar mais · ~{} créditos", &[&TYPICAL_CREDITS_THINKING])
        }
        (_, false) => crate::i18n::tr("Padrão · sua chave").to_owned(),
        (_, true) => crate::i18n::tr("Pensar mais · sua chave").to_owned(),
    };
    if !matches!(mode, Mode::Hosted | Mode::Anthropic) {
        let text = format!("{} · {}", mode.label(), s.model());
        if chat::chip(ui, RichText::new(text).small())
            .named(crate::i18n::tr("Preferências"))
            .clicked()
        {
            asked.settings = true;
        }
        return;
    }
    let chip = chat::chip(
        ui,
        RichText::new(format!("{} {}", says(s.think_more), icon::CARET_DOWN)).small(),
    )
    .on_hover_text(crate::i18n::tr(
        "Pensar mais usa um modelo maior: acerta mais e custa cerca de 8 vezes mais.",
    ));
    egui::Popup::menu(&chip).show(|ui| {
        ui.selectable_value(&mut s.think_more, false, says(false));
        ui.selectable_value(&mut s.think_more, true, says(true));
    });
}

/// Preferences → "Avançado: usar sua própria chave": the person's own key
/// (Anthropic, `OpenAI`, `OpenRouter`) or a model on their machine, instead of
/// the credits. The free way, kept whole, out of the panel's way.
pub(crate) fn advanced(ui: &mut egui::Ui, app: &mut NewEraApp) {
    let a = &mut app.assistant;
    let s = &mut app.settings.assistant;
    if s.mode == Mode::Unset {
        s.mode = Mode::Hosted;
    }
    let t = crate::theme::of(ui.visuals());
    egui::CollapsingHeader::new(format!(
        "{} {}",
        icon::MAGIC_WAND,
        crate::i18n::tr("Avançado: usar sua própria chave")
    ))
    .id_salt("assistant_advanced")
    .show(ui, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(crate::i18n::tr(
                    "O assistente usa os créditos do 3D New Era. Aqui ele passa a usar a sua própria chave de API, que vai direto ao provedor e é cobrada por ele, ou um modelo no seu computador, de graça.",
                ))
                .small()
                .color(t.ink_dim),
            )
            .wrap(),
        );
        ui.add_space(4.0);
        let credits = format!(
            "{} — {}",
            Mode::Hosted.label(),
            crate::i18n::tr("créditos da sua conta")
        );
        // A request keeps the provider it started with.
        let idle = !a.running();
        let mut changed = ui
            .add_enabled(idle, egui::RadioButton::new(s.mode == Mode::Hosted, credits))
            .clicked();
        if changed {
            s.mode = Mode::Hosted;
        }
        for mode in Mode::CHOICES {
            let label = if mode == Mode::Ollama {
                format!(
                    "{} — {}",
                    mode.label(),
                    crate::i18n::tr("modelo local, experimental")
                )
            } else {
                format!("{} — {}", mode.label(), crate::i18n::tr("sua chave"))
            };
            if ui
                .add_enabled(idle, egui::RadioButton::new(s.mode == mode, label))
                .clicked()
            {
                s.mode = mode;
                changed = true;
            }
        }
        if changed {
            a.key_input.clear();
            a.key_note = None;
        }
        let mode = s.mode();
        if mode == Mode::Hosted {
            return;
        }
        ui.add_space(6.0);
        ui.label(crate::i18n::tr("Modelo"));
        ui.add(
            egui::TextEdit::singleline(&mut s.model)
                .hint_text(mode.default_model())
                .desired_width(f32::INFINITY),
        );
        if mode == Mode::Anthropic {
            ui.checkbox(
                &mut s.think_more,
                crate::i18n::tr("Pensar mais (modelo maior, custa cerca de 8 vezes mais)"),
            );
        }
        if mode == Mode::Ollama {
            ui.label(crate::i18n::tr("Endereço do Ollama"));
            ui.add(
                egui::TextEdit::singleline(&mut s.ollama_url)
                    .hint_text(Preset::Ollama.base_url())
                    .desired_width(f32::INFINITY),
            );
        }
        if mode.needs_key() {
            ui.add_space(6.0);
            let saved = crate::assistant_keys::load(mode.provider()).is_some();
            ui.label(if saved {
                crate::i18n::tr("Chave guardada. Cole outra para trocar.")
            } else {
                crate::i18n::tr("Sua chave de API")
            });
            ui.add(
                egui::TextEdit::singleline(&mut a.key_input)
                    .password(true)
                    .desired_width(f32::INFINITY),
            );
            #[cfg(target_arch = "wasm32")]
            ui.label(
                RichText::new(crate::i18n::tr(
                    "A chave fica guardada neste navegador e qualquer script desta página consegue lê-la. Use uma chave com limite de gasto no provedor.",
                ))
                .small()
                .color(t.warn),
            );
            #[cfg(not(target_arch = "wasm32"))]
            ui.label(
                RichText::new(crate::i18n::tr(
                    "A chave fica no chaveiro do sistema e vai direto ao provedor: o 3D New Era nunca a vê.",
                ))
                .small()
                .color(t.ink_dim),
            );
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Pronto")).clicked() {
                    let key = a.key_input.trim().to_owned();
                    a.key_note = None;
                    if !key.is_empty() {
                        match crate::assistant_keys::save(mode.provider(), &key) {
                            Ok(_) => a.key_input.clear(),
                            Err(why) => a.key_note = Some(why),
                        }
                    }
                }
                if saved && ui.button(crate::i18n::tr("Esquecer a chave")).clicked() {
                    crate::assistant_keys::forget(mode.provider());
                }
            });
        }
        if let Some(note) = &a.key_note {
            ui.label(RichText::new(note).small().color(t.warn));
        }
    });
}

/// Forgets the account's session; the panel goes back to the sign-in card.
fn sign_out(a: &mut Assistant, ctx: &egui::Context) {
    a.account.sign_out(ctx);
    a.credits_open = false;
    a.queued = false;
    a.out_at = None;
    a.session = None;
}

/// The credits panel: the balance, the statement, the price of each render
/// and the ways to buy more.
fn credits_window(a: &mut Assistant, ctx: &egui::Context) {
    if !a.credits_open {
        return;
    }
    let mut open = true;
    let comma = crate::i18n::decimal_comma();
    egui::Window::new(crate::i18n::tr("Créditos"))
        .open(&mut open)
        .default_width(360.0)
        .collapsible(false)
        .show(ctx, |ui| {
            let t = crate::theme::of(ui.visuals());
            match a.account.credits.clone() {
                None => {
                    ui.spinner();
                }
                Some(c) => {
                    ui.label(
                        RichText::new(crate::i18n::fill(
                            "{} créditos",
                            &[&crate::hosted::thousands(c.credits, comma)],
                        ))
                        .size(22.0)
                        .strong(),
                    );
                    ui.label(
                        RichText::new(crate::i18n::fill(
                            "Do plano: {} · De pacotes: {}",
                            &[&c.plan, &c.topup],
                        ))
                        .small()
                        .color(t.ink_dim),
                    );
                    if let Some(free) = c.free_photos {
                        ui.label(
                            RichText::new(crate::i18n::fill(
                                "{} de {} fotos grátis",
                                &[&free.left(), &free.quota],
                            ))
                            .small()
                            .color(t.ink_dim),
                        );
                    }
                    if !c.ai_enabled {
                        ui.label(
                            RichText::new(crate::i18n::tr(
                                "O assistente hospedado está desligado agora. Use a sua própria chave enquanto isso.",
                            ))
                            .small()
                            .color(t.warn),
                        );
                    }
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        if chat::accent_button(ui, crate::i18n::tr("Assinar Pro")).clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(c.buy.membership_url()));
                        }
                        if chat::quiet_button(ui, crate::i18n::tr("Comprar créditos")).clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(c.buy.extras_url()));
                        }
                    });
                    link_code(ui, &c.buy);
                    ui.separator();
                    ui.label(RichText::new(crate::i18n::tr("Extrato")).strong());
                    if c.statement.is_empty() {
                        ui.label(
                            RichText::new(crate::i18n::tr("Nada no extrato ainda."))
                                .color(t.ink_dim),
                        );
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("credits_statement")
                        .max_height(220.0)
                        .show(ui, |ui| {
                            egui::Grid::new("credits_statement_grid")
                                .striped(true)
                                .num_columns(3)
                                .show(ui, |ui| {
                                    for e in &c.statement {
                                        let when: String =
                                            e.at.replace('T', " ").chars().take(16).collect();
                                        ui.label(RichText::new(when).small().color(t.ink_dim));
                                        ui.label(crate::hosted::what_label(&e.what));
                                        let color = if e.milli < 0 { t.ink } else { t.ok };
                                        ui.label(
                                            RichText::new(crate::hosted::milli_text(e.milli, comma))
                                                .color(color),
                                        );
                                        ui.end_row();
                                    }
                                });
                        });
                    ui.separator();
                    ui.label(RichText::new(crate::i18n::tr("Preço de cada render")).strong());
                    egui::Grid::new("credits_prices_grid")
                        .num_columns(3)
                        .show(ui, |ui| {
                            for r in &c.renders {
                                ui.label(crate::hosted::render_label(r));
                                #[allow(clippy::cast_precision_loss)]
                                let mp = format!("{:.1}", r.max_pixels as f64 / 1_000_000.0);
                                let mp = if comma { mp.replace('.', ",") } else { mp };
                                ui.label(
                                    RichText::new(crate::i18n::fill("até {} MP", &[&mp]))
                                        .small()
                                        .color(t.ink_dim),
                                );
                                ui.label(crate::i18n::fill("{} créditos", &[&r.credits]));
                                ui.end_row();
                            }
                        });
                    if !c.prices_version.is_empty() {
                        ui.label(
                            RichText::new(crate::i18n::fill(
                                "Tabela de preços de {}",
                                &[&c.prices_version],
                            ))
                            .small()
                            .color(t.ink_faint),
                        );
                    }
                }
            }
            if let Some(note) = &a.account.note {
                ui.label(RichText::new(note).small().color(t.warn));
            }
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Atualizar")).clicked() {
                    a.account.want_credits();
                }
                if ui.button(crate::i18n::tr("Sair da conta")).clicked() {
                    sign_out(a, ctx);
                }
            });
        });
    if !open {
        a.credits_open = false;
    }
}

/// Sends the request typed in.
fn send(app: &mut NewEraApp, ctx: &egui::Context) {
    let request = app.assistant.prompt.trim().to_owned();
    // A request queued for its session comes back through here.
    app.assistant.queued = false;
    if request.is_empty() || app.assistant.live.is_some() {
        return;
    }
    // The previous session goes to the count before the next one starts.
    flush(&mut app.assistant);
    let s = app.settings.assistant.clone();
    let mode = s.mode();
    // Every provider has a default model; this only guards the arithmetic.
    let model = s.model();
    if model.is_empty() {
        app.assistant
            .cannot(crate::i18n::tr("Escolha um modelo antes."));
        app.preferences = true;
        return;
    }
    let wire: Box<dyn Wire + Send> = match mode {
        Mode::Anthropic | Mode::OpenAi | Mode::OpenRouter => {
            let Some(key) = crate::assistant_keys::load(mode.provider()) else {
                app.assistant.cannot(crate::i18n::tr(
                    "Falta a chave de API. Cole-a em Preferências › Avançado.",
                ));
                app.preferences = true;
                return;
            };
            match mode {
                Mode::Anthropic => {
                    let wire = Anthropic::new(key, None);
                    #[cfg(target_arch = "wasm32")]
                    let wire = wire.from_browser();
                    Box::new(wire)
                }
                Mode::OpenAi => Box::new(OpenAiCompatible::new(Preset::OpenAi, Some(key), None)),
                _ => Box::new(OpenAiCompatible::new(Preset::OpenRouter, Some(key), None)),
            }
        }
        Mode::Ollama => Box::new(OpenAiCompatible::new(
            Preset::Ollama,
            None,
            Some(s.ollama_url.clone()),
        )),
        Mode::Unset | Mode::Hosted => {
            let a = &mut app.assistant;
            // Switched off on the service: said at once, instead of after the
            // retries a 503 gets.
            if a.account.balance.is_some_and(|b| !b.enabled) {
                a.account.stale_balance();
                a.cannot(crate::i18n::tr(
                    "O assistente hospedado está desligado agora. Use a sua própria chave enquanto isso.",
                ));
                return;
            }
            match a.account.fresh(ctx) {
                // The same request the app always sends: the service may put
                // its own system prompt in, and charges the credits.
                Fresh::Ready(token) => Box::new(Anthropic::hosted(token, HOSTED_BASE_URL)),
                Fresh::Waiting => {
                    a.queued = true;
                    ctx.request_repaint();
                    return;
                }
                Fresh::Out => {
                    a.cannot(crate::i18n::tr(
                        "Entre com a sua conta do 3D New Era para usar os créditos.",
                    ));
                    return;
                }
                Fresh::Failed(why) => {
                    a.cannot(crate::i18n::fill(
                        "Não foi possível renovar a sessão: {}",
                        &[&why],
                    ));
                    return;
                }
            }
        }
    };
    let cap = if mode == Mode::Hosted {
        HOSTED_CAP_USD
    } else {
        CAP_PER_REQUEST_USD
    };
    let prices = Prices::embedded();
    let a = &mut app.assistant;
    let session = match a.session.take() {
        Some(mut session) if a.session_model == model => {
            session.follow_up(&request);
            session
        }
        _ => {
            let config = Config::new(&model, s.effort());
            // With a known price (the Anthropic models the table has) the
            // session has a bill and a cap; the others run with no estimated
            // cost.
            match Session::new(config.clone(), &prices, &request) {
                Ok(session) => session,
                Err(_) => Session::unpriced(config, &prices, &request),
            }
        }
    };
    a.session_model = model;
    a.last_request.clone_from(&request);
    a.begin(request);
    a.prompt.clear();
    a.live = Some(crate::assistant_run::start(
        session,
        wire,
        app.document.clone(),
        ctx.clone(),
        cap,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A refusal for want of credits shows the card until a balance read
    /// after it sets the mark; a balance held from before does not.
    #[test]
    fn the_out_of_credits_mark_comes_after_the_refusal() {
        let mut a = Assistant::default();
        assert!(!a.out_of_credits());
        a.refused_at = Some(web_time::Instant::now());
        assert!(
            a.out_of_credits(),
            "the card shows while the balance is read"
        );
        a.refused_at = None;
        a.out_at = Some(10);
        assert!(a.out_of_credits());
    }

    #[test]
    fn every_ending_has_a_name_the_count_accepts() {
        for (finish, name) in [
            (Finish::Done, "done"),
            (Finish::Stopped, "stopped"),
            (Finish::StepLimit, "limit"),
            (Finish::MaxTokens, "limit"),
            (Finish::Refused, "refused"),
            (Finish::Budget, "budget"),
            (Finish::Error("x".into()), "error"),
        ] {
            assert_eq!(result_name(&finish), name);
        }
    }

    /// No provider leaves the model blank: a request never stops to ask for
    /// one ("Escolha um modelo antes." came from Ollama, `OpenAI` and
    /// `OpenRouter` with nothing typed).
    #[test]
    fn every_provider_has_a_default_model() {
        let mut s = Settings {
            mode: Mode::Anthropic,
            ..Settings::default()
        };
        assert_eq!(s.model(), "claude-haiku-5-5");
        assert_eq!(s.effort(), Effort::Medium);
        s.think_more = true;
        assert_eq!(s.model(), "claude-opus-5-5");
        assert_eq!(s.effort(), Effort::Low);
        s.think_more = false;
        for mode in [
            Mode::Unset,
            Mode::Hosted,
            Mode::Anthropic,
            Mode::OpenAi,
            Mode::OpenRouter,
            Mode::Ollama,
        ] {
            s.mode = mode;
            assert!(!s.model().is_empty(), "{mode:?}");
        }
        s.mode = Mode::Ollama;
        assert_eq!(s.model(), "qwen3:8b");
        s.model = "llama3".into();
        assert_eq!(s.model(), "llama3", "what is typed wins");
        assert!(!Mode::Ollama.needs_key() && Mode::OpenRouter.needs_key());
    }

    /// A settings file from before the credits answers on the credits:
    /// Haiku at medium effort.
    #[test]
    fn the_default_is_the_credits_on_haiku() {
        let s = Settings::default();
        assert_eq!(s.mode(), Mode::Hosted);
        assert_eq!(s.model(), "claude-haiku-5-5");
        assert_eq!(s.effort(), Effort::Medium);
        assert_eq!(Mode::Unset.paid_by(), "hosted");
    }

    /// On credits there is no key and no model box: Haiku by default, Opus to
    /// think more, whatever was typed for another provider.
    #[test]
    fn credits_take_haiku_or_opus_and_no_key() {
        let mut s = Settings {
            mode: Mode::Hosted,
            model: "gpt-typed-for-openai".into(),
            ..Settings::default()
        };
        assert_eq!(s.model(), "claude-haiku-5-5");
        s.think_more = true;
        assert_eq!(s.model(), "claude-opus-5-5");
        assert_eq!(s.effort(), Effort::Low);
        assert!(!Mode::Hosted.needs_key());
        assert_eq!(Mode::Hosted.provider(), "newera-hosted");
        assert_eq!(Mode::Hosted.paid_by(), "hosted");
        assert_eq!(Mode::Ollama.paid_by(), "local");
        assert_eq!(Mode::Anthropic.paid_by(), "byok");
    }

    /// The screenshot that started this: "Escolha um modelo antes." left
    /// above a request that was running. What stopped one attempt goes as
    /// soon as a request goes, and says nothing while one runs.
    #[test]
    fn a_note_from_a_failed_attempt_never_sits_above_a_running_request() {
        let mut a = Assistant::default();
        a.cannot("Escolha um modelo antes.");
        a.cannot("Falta a chave de API.");
        assert_eq!(
            a.lines
                .iter()
                .filter(|l| matches!(l, Line::Setup(_)))
                .count(),
            1,
            "one at a time"
        );
        a.begin("um quarto".into());
        assert_eq!(
            a.lines,
            vec![Line::You("um quarto".into()), Line::Work(Work::default())]
        );
    }

    /// The tools of one request fold into its one row; the text goes below.
    #[test]
    fn a_request_s_tools_fold_into_one_row() {
        let mut a = Assistant::default();
        a.begin("um quarto".into());
        for event in [
            Event::ToolCalled {
                name: "home".into(),
                input: serde_json::Value::Null,
            },
            Event::ToolDone {
                name: "home".into(),
                ok: true,
                said: String::new(),
            },
            Event::ToolCalled {
                name: "place".into(),
                input: serde_json::Value::Null,
            },
            Event::Text("  Pronto: **cama** no lugar.  ".into()),
            Event::Text("   ".into()),
        ] {
            a.heard(event);
        }
        assert_eq!(a.lines.len(), 3, "{:?}", a.lines);
        let Line::Work(w) = &a.lines[1] else {
            panic!("{:?}", a.lines[1]);
        };
        assert_eq!(w.steps.len(), 2);
        assert_eq!(w.steps[1].ok, None, "place still running");
        assert_eq!(a.lines[2], Line::Said("Pronto: **cama** no lugar.".into()));
    }

    /// The panel opens at launch (outside the tests that drive the whole
    /// window), and whether it was closed is not kept.
    #[test]
    fn the_panel_opens_each_launch_and_closing_is_not_kept() {
        assert_eq!(Assistant::at_launch().open, !cfg!(test));
        let kept = serde_json::to_value(Settings::default()).unwrap();
        assert!(kept.get("open").is_none(), "{kept}");
    }

    /// The wire on credits: the account's token as a bearer, never
    /// `x-api-key`, to the project's service, and named for the telemetry.
    #[test]
    fn the_hosted_wire_sends_a_bearer_and_no_key() {
        let wire = Anthropic::hosted("acc-token", HOSTED_BASE_URL);
        assert_eq!(wire.name(), Mode::Hosted.provider());
        let tools = Vec::new();
        let messages = [newera_agent::Message::user("a bedroom")];
        let request = wire.build(&newera_agent::provider::Turn {
            model: "claude-haiku-5-5",
            effort: Effort::Medium,
            max_tokens: 100,
            system: "s",
            tools: &tools,
            loading: &newera_agent::provider::ToolLoading::All,
            messages: &messages,
            clear_tool_results: false,
        });
        assert_eq!(request.url, "https://mcp.3dneweraai.com/ai/v1/messages");
        assert!(
            request
                .headers
                .contains(&("authorization".to_owned(), "Bearer acc-token".to_owned()))
        );
        assert!(request.headers.iter().all(|(h, _)| h != "x-api-key"));
        assert!(
            request
                .headers
                .iter()
                .all(|(h, _)| h != "anthropic-dangerous-direct-browser-access"),
            "the project's service is not Anthropic's API"
        );
    }

    /// A refused session on credits is renewed once and the request goes
    /// again by itself, when nothing ran; the second refusal asks to sign in.
    #[test]
    fn a_refused_session_is_renewed_once() {
        let mut a = Assistant {
            last_request: "a bedroom".into(),
            ..Assistant::default()
        };
        a.begin("a bedroom".into());
        assert_eq!(hosted_note(&mut a, Trouble::SignIn, 0), None);
        assert!(a.queued && a.renewed);
        assert_eq!(a.prompt, "a bedroom");
        assert!(a.lines.is_empty(), "the request shows once, when it goes");
        let mut midway = Assistant::default();
        assert!(hosted_note(&mut midway, Trouble::SignIn, 3).is_some());
        assert!(!midway.queued, "what ran is not run twice");
        for trouble in [Trouble::NoCredits, Trouble::Off, Trouble::Cap] {
            assert!(hosted_note(&mut Assistant::default(), trouble, 0).is_some());
        }
    }

    /// Refused for want of credits: the card shows until the balance grows.
    #[test]
    fn out_of_credits_lasts_until_credits_come_in() {
        let mut a = Assistant::default();
        assert!(!a.out_of_credits());
        hosted_note(&mut a, Trouble::NoCredits, 0);
        assert!(a.out_of_credits());
        a.account = crate::hosted_account::Account::signed_in_for_test(Some(credits(0)));
        follow_balance(&mut a);
        assert!(a.out_of_credits(), "nothing left");
        a.account = crate::hosted_account::Account::signed_in_for_test(Some(credits(1000)));
        follow_balance(&mut a);
        assert!(!a.out_of_credits(), "bought");
    }

    pub(super) fn credits(n: i64) -> crate::hosted::Credits {
        crate::hosted::read_credits(&format!(
            r#"{{
                "credits": {n}, "plan": 0, "topup": {n}, "statement": [], "ai_enabled": true,
                "prices": {{"version": "2026-12-07", "renders": [
                    {{"item": "photo", "quality": "good", "max_pixels": 960000, "credits": 10}}
                ]}},
                "free_photos": {{"used": 3, "quota": 20}},
                "buy": {{
                    "membership_url": "https://buymeacoffee.com/leandrodaf/membership",
                    "extras_url": "https://buymeacoffee.com/leandrodaf/extras",
                    "link_code": "NE-7Q4K9M2X",
                    "memberships": [
                        {{"id": "pro-month", "period": "month", "usd": 15, "credits": 1500}},
                        {{"id": "pro-year", "period": "year", "usd": 150, "credits": 18000}}
                    ],
                    "packages": [
                        {{"id": "extra-1000", "usd": 10, "credits": 1000}},
                        {{"id": "extra-2100", "usd": 20, "credits": 2100}}
                    ]
                }}
            }}"#
        ))
        .expect("a well-formed answer")
    }
}

/// Pictures of the panel, for review. They need a GPU (lavapipe in CI), so
/// they are ignored here and run in the "Review snapshot" job:
/// `UPDATE_SNAPSHOTS=1` draws them again (see CONTRIBUTING.md).
#[cfg(test)]
mod snapshots {
    use egui_kittest::Harness;

    use super::*;

    type State = (Assistant, Settings);

    /// The panel alone, at the width it docks at, in the night theme.
    fn harness(a: Assistant) -> Harness<'static, State> {
        let s = Settings {
            mode: Mode::Hosted,
            ..Settings::default()
        };
        let mut h = Harness::builder()
            .with_size(egui::vec2(380.0, 720.0))
            .with_step_dt(1.0 / 60.0)
            .with_theme(egui::Theme::Dark)
            .with_accessibility_check(false)
            .with_context_setup(|ctx| {
                let mut fonts = egui::FontDefinitions::default();
                crate::icon::add_to_fonts(&mut fonts);
                crate::i18n::add_fonts(&mut fonts, crate::i18n::Lang::Pt);
                ctx.set_fonts(fonts);
                crate::theme::apply(ctx);
            })
            .wgpu()
            .build_ui_state(
                |ui, (a, s): &mut State| {
                    let t = crate::theme::of(ui.visuals());
                    egui::Frame::new().fill(t.chat).show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        let _ = panel(ui, a, s);
                    });
                },
                (a, s),
            );
        h.run_steps(4);
        h
    }

    fn signed_in(credits: i64) -> Assistant {
        Assistant {
            open: true,
            account: crate::hosted_account::Account::signed_in_for_test(Some(
                super::tests::credits(credits),
            )),
            ..Assistant::default()
        }
    }

    fn requested(a: &mut Assistant) {
        a.begin("Mobilie o quarto de 4 × 5 m e gere uma foto".into());
        for (tool, ok) in [("home", true), ("layout", true), ("catalog", true)] {
            a.heard(Event::ToolCalled {
                name: tool.into(),
                input: serde_json::Value::Null,
            });
            a.heard(Event::ToolDone {
                name: tool.into(),
                ok,
                said: String::new(),
            });
        }
        a.heard(Event::ToolCalled {
            name: "place".into(),
            input: serde_json::Value::Null,
        });
    }

    #[test]
    #[ignore = "renders with wgpu: the Review snapshot job runs it"]
    fn assistant_empty() {
        harness(signed_in(491)).snapshot("assistant_empty");
    }

    #[test]
    #[ignore = "renders with wgpu: the Review snapshot job runs it"]
    fn assistant_running() {
        let mut a = signed_in(491);
        requested(&mut a);
        a.live = Some(Shared::default());
        let mut h = harness(a);
        h.run_steps(2);
        h.snapshot("assistant_running");
    }

    #[test]
    #[ignore = "renders with wgpu: the Review snapshot job runs it"]
    fn assistant_finished() {
        let mut a = signed_in(488);
        requested(&mut a);
        a.heard(Event::ToolDone {
            name: "place".into(),
            ok: true,
            said: String::new(),
        });
        a.heard(Event::ToolCalled {
            name: "render_photo".into(),
            input: serde_json::Value::Null,
        });
        a.heard(Event::ToolDone {
            name: "render_photo".into(),
            ok: true,
            said: String::new(),
        });
        a.heard(Event::Text(
            "Pronto! O quarto de **4 × 5 m** ficou assim:\n\n- cama de casal encostada na parede norte\n- duas mesas de cabeceira e um guarda-roupa de `2,40 m`\n- a foto está na aba **Render**\n\nQuer que eu troque o piso?"
                .into(),
        ));
        if let Some(w) = a.work() {
            w.finish();
        }
        harness(a).snapshot("assistant_finished");
    }

    #[test]
    #[ignore = "renders with wgpu: the Review snapshot job runs it"]
    fn assistant_signed_out() {
        harness(Assistant {
            open: true,
            ..Assistant::default()
        })
        .snapshot("assistant_signed_out");
    }

    #[test]
    #[ignore = "renders with wgpu: the Review snapshot job runs it"]
    fn assistant_out_of_credits() {
        let mut a = signed_in(0);
        a.begin("Gere uma foto da sala".into());
        if let Some(w) = a.work() {
            w.finish();
        }
        if let Some(note) = hosted_note(&mut a, Trouble::NoCredits, 0) {
            a.lines.push(Line::Note(note));
        }
        harness(a).snapshot("assistant_out_of_credits");
    }
}
