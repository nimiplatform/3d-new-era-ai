//! Crash reports and usage notes, sent to Sentry.
//!
//! On by default, off with one switch that is kept between runs and honoured
//! at once — no restart. `NEWERA_TELEMETRY=0` turns it off for a run, for
//! machines that cannot keep a setting.
//!
//! The DSN is baked in at build time from `NEWERA_SENTRY_DSN` (a CI secret;
//! locally, a git-ignored `.env.local` the Makefile reads). A DSN inside a
//! shipped binary can be read out of it, as with every client-side Sentry key:
//! it lets its holder *send* events, never read them, and Sentry's rate limits
//! and inbound filters bound what that costs.
//!
//! A build made without one — anybody who compiles the app themselves, and the
//! installers when there is no release for that machine — reports through
//! `3dneweraai.com/ping/sentry`, the project's own endpoint, which holds the
//! DSN (see `tunnel.rs`). So a crash on a machine that built its own copy is
//! seen too. A build to work on and CI stay out of it either way.
//!
//! What is sent: panics with their backtrace, `error!` logs as events, and the
//! `warn!`/`info!` before them as breadcrumbs and as logs; the OS and app
//! version; one session per run, so each release has a crash-free rate; how
//! long each MCP tool took (the tool's name, never its arguments); and, when
//! the process itself dies (a driver, a stack overflow, an abort), a minidump
//! of its threads taken by a crash reporter process of its own. What is not:
//! IP addresses and hostnames (`send_default_pii` off), the MCP token, and the
//! plan itself — except what a minidump holds, which is the memory of the
//! threads' stacks at the moment of the crash.
//!
//! [`analytics`] rides the same switch and counts one thing: that the app was
//! opened, and on what. It goes through the same endpoint, for the same
//! reason.

#[cfg(not(target_arch = "wasm32"))]
pub mod analytics;
#[cfg(not(target_arch = "wasm32"))]
mod gate;
#[cfg(not(target_arch = "wasm32"))]
mod tunnel;
#[cfg(not(target_arch = "wasm32"))]
pub mod update;

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether reports go out, read once from the settings file and then kept in
/// memory so a switch in the menu applies to the very next event.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// A newer release is out: what goes wrong in this build has been fixed, or
/// is being fixed, in a later one, so errors and crashes from it are not
/// sent. Notes are: they are someone telling us something on purpose.
static OUTDATED: AtomicBool = AtomicBool::new(false);
static LOADED: std::sync::Once = std::sync::Once::new();

/// A settings directory set by a test, so it never flips the switch of the
/// machine it runs on.
static TEST_DIR: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Keeps settings and notes in `dir` for the rest of this process. For tests;
/// call it before anything reads the switch.
#[doc(hidden)]
pub fn use_config_dir(dir: PathBuf) {
    if let Ok(mut slot) = TEST_DIR.lock() {
        *slot = Some(dir);
    }
}

/// Where this app keeps its settings: the telemetry switch, the installation
/// id, and the assistant's key when the system has no keychain.
pub fn config_dir() -> PathBuf {
    if let Some(dir) = TEST_DIR.lock().ok().and_then(|d| d.clone()) {
        return dir;
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| {
                let home = PathBuf::from(home);
                if cfg!(target_os = "macos") {
                    home.join("Library").join("Application Support")
                } else {
                    home.join(".config")
                }
            })
        })
        .unwrap_or_else(temp_dir);
    base.join("3d-new-era-ai")
}

/// The system's temporary folder, the last resort for a folder of ours. A
/// browser has none: `std::env::temp_dir` panics there and stops the editor
/// at /app/, so it gets a path that reads and writes nothing (every file
/// call answers an error, which the callers already handle).
fn temp_dir() -> PathBuf {
    #[cfg(target_arch = "wasm32")]
    {
        PathBuf::from("/")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::temp_dir()
    }
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct Settings {
    /// `None` until someone chooses: the default is on.
    #[serde(default)]
    telemetry: Option<bool>,
}

fn settings_path() -> PathBuf {
    config_dir().join("telemetry.json")
}

fn off_by_environment() -> bool {
    std::env::var("NEWERA_TELEMETRY").is_ok_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no"
        )
    })
}

fn load() {
    LOADED.call_once(|| {
        let chosen = std::fs::read_to_string(settings_path())
            .ok()
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
            .and_then(|s| s.telemetry);
        ENABLED.store(
            chosen.unwrap_or(true) && !off_by_environment(),
            Ordering::Relaxed,
        );
    });
}

/// Whether telemetry is on: the person's choice, on when never made.
pub fn enabled() -> bool {
    load();
    ENABLED.load(Ordering::Relaxed)
}

/// The choice as the settings file has it now, not as this process read it
/// when it started.
#[cfg(not(target_arch = "wasm32"))]
fn chosen_on_disk() -> bool {
    if off_marker().exists() {
        return false;
    }
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
        .and_then(|s| s.telemetry)
        .unwrap_or(true)
        && !off_by_environment()
}

/// The environment variable that marks the crash reporter process.
#[cfg(not(target_arch = "wasm32"))]
const CRASH_REPORTER: &str = "NEWERA_CRASH_REPORTER";

/// A second record of an opt-out, in the temporary folder, for the crash
/// reporter: should the settings file fail to be written and the message to
/// the reporter be lost, this one still says off. The app clears it when it
/// starts with telemetry on.
#[cfg(not(target_arch = "wasm32"))]
fn off_marker() -> PathBuf {
    std::env::temp_dir().join("3d-new-era-ai-telemetry-off")
}

/// The tag the app sets on the crash reporter's scope when telemetry is
/// turned off; a crash captured with it is dropped there, never sent.
#[cfg(not(target_arch = "wasm32"))]
const OFF_IN_THE_APP: &str = "telemetry.off";

/// Whether this build is behind the latest release (checked once a run, in
/// the background, see [`init`]).
#[must_use]
pub fn outdated() -> bool {
    OUTDATED.load(Ordering::Relaxed)
}

/// Says this build is behind the latest release.
pub fn set_outdated() {
    OUTDATED.store(true, Ordering::Relaxed);
}

/// Whether an event is one this build should not send: an error or crash
/// from a build a newer release replaced, or the crash reporter failing to
/// open its socket where the system does not allow one (a sandbox, a
/// locked-down temporary folder), which is expected there and harmless.
#[cfg(not(target_arch = "wasm32"))]
fn unwanted(event: &sentry::protocol::Event<'static>) -> bool {
    // A note is someone telling us something on purpose: it always goes,
    // whatever it quotes.
    if event.tags.contains_key("note.kind") {
        return false;
    }
    if OUTDATED.load(Ordering::Relaxed) {
        return true;
    }
    let says = |text: &str| text.contains("CreateServer: Failed to create server");
    event.message.as_deref().is_some_and(says)
        || event
            .logentry
            .as_ref()
            .is_some_and(|entry| says(&entry.message))
        // As `capture_error` sends it: the error's type, and its text apart.
        || event.exception.values.iter().any(|e| {
            e.ty == "CreateServer"
                && e.value
                    .as_deref()
                    .is_some_and(|v| v.starts_with("Failed to create server"))
                || e.value.as_deref().is_some_and(says)
        })
}

/// Whether this process is the crash reporter.
#[cfg(not(target_arch = "wasm32"))]
fn is_crash_reporter() -> bool {
    std::env::var_os(CRASH_REPORTER).is_some()
}

/// Whether anything may leave this process now. The crash reporter reads the
/// settings file again: the switch was flipped in the app's process, not in
/// its own. (It also hears the switch directly, for when the file could not be
/// written: see [`set_enabled`] and `OFF_IN_THE_APP`.)
#[cfg(not(target_arch = "wasm32"))]
fn sending() -> bool {
    if is_crash_reporter() {
        chosen_on_disk()
    } else {
        ENABLED.load(Ordering::Relaxed)
    }
}

/// Turns telemetry on or off, now and for the next runs.
///
/// # Errors
/// When the choice cannot be written; it still applies to this run.
pub fn set_enabled(on: bool) -> std::io::Result<()> {
    load();
    ENABLED.store(on, Ordering::Relaxed);
    // The crash reporter is told first, over its own channel: a settings file
    // that cannot be written must not leave it sending after an opt-out.
    #[cfg(not(target_arch = "wasm32"))]
    {
        if on {
            let _ = std::fs::remove_file(off_marker());
        } else {
            let _ = std::fs::write(off_marker(), b"off");
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    sentry::with_integration(
        |reporter: &sentry::integrations::minidump::MinidumpIntegration, _| {
            reporter.set_tag(OFF_IN_THE_APP.to_owned(), (!on).then(|| "true".to_owned()));
        },
    );
    let path = settings_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(&Settings {
        telemetry: Some(on),
    })
    .map_err(std::io::Error::other)?;
    std::fs::write(path, json)
}

/// The DSN this build reports to, if it has one.
fn dsn() -> Option<String> {
    let given = |d: &String| !d.trim().is_empty();
    std::env::var("NEWERA_SENTRY_DSN")
        .ok()
        .filter(given)
        .or_else(|| option_env!("NEWERA_SENTRY_DSN").map(str::to_owned))
        .filter(given)
}

/// Where a build without a DSN of its own sends its crash reports: the
/// project's endpoint, which holds the DSN and signs the envelope.
#[cfg(not(target_arch = "wasm32"))]
const TUNNEL: &str = "https://3dneweraai.com/ping/sentry";

/// A DSN standing in for the one such a build does not have. Sentry's client
/// needs one to start at all, and the endpoint replaces it with the real one;
/// nothing is ever sent to this host.
#[cfg(not(target_arch = "wasm32"))]
const TUNNEL_DSN: &str = "https://tunnel@3dneweraai.com/0";

/// Whether a build made without the project's keys may report through the
/// endpoint that holds them.
///
/// Yes for a release built from source — somebody installed the app and their
/// crashes are worth seeing. No for a build to work on and no in CI: those
/// crashes are already in front of whoever caused them, and counting them
/// would drown the number this is for.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn a_keyless_build_may_report() -> bool {
    !cfg!(debug_assertions) && !in_ci()
}

/// Whether this is a machine running the project's own checks rather than
/// somebody's copy of the app.
#[cfg(not(target_arch = "wasm32"))]
fn in_ci() -> bool {
    ["CI", "GITHUB_ACTIONS"].into_iter().any(|name| {
        std::env::var(name).is_ok_and(|value| {
            let value = value.trim().to_ascii_lowercase();
            !value.is_empty() && value != "0" && value != "false"
        })
    })
}

/// The endpoint a build without a DSN reports through, when it may.
/// `NEWERA_SENTRY_TUNNEL` points it somewhere else, for working on that
/// endpoint, and asking for it is reason enough to report from a build that
/// would otherwise stay quiet.
#[cfg(not(target_arch = "wasm32"))]
fn tunnel_url() -> Option<String> {
    if let Some(url) = std::env::var("NEWERA_SENTRY_TUNNEL")
        .ok()
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
    {
        return Some(url);
    }
    a_keyless_build_may_report().then(|| TUNNEL.to_owned())
}

/// Whether this build can report at all: it was built with a DSN, or it may
/// use the endpoint that has one.
#[cfg(not(target_arch = "wasm32"))]
pub fn available() -> bool {
    dsn().is_some() || tunnel_url().is_some()
}

/// Whether this build can report at all (it was built with a DSN).
#[cfg(target_arch = "wasm32")]
pub fn available() -> bool {
    dsn().is_some()
}

/// Keeps the reporter alive: dropping it flushes what is pending.
pub struct Guard {
    #[cfg(not(target_arch = "wasm32"))]
    _client: Option<sentry::ClientInitGuard>,
}

impl std::fmt::Debug for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Guard").finish_non_exhaustive()
    }
}

/// Starts reporting, when this build has a DSN. Call first thing in `main`
/// and keep the guard until the program ends. `mode` names how the program
/// runs (`gui`, `serve`, `mcp`) so reports can be told apart.
///
/// For a run of the app (any mode but `cli`) with telemetry on, this also
/// starts the crash reporter: the same executable, started again with the
/// same arguments, which never gets past this call — it waits for this
/// process to crash, writes the minidump and sends it. So nothing before
/// this call may have an effect of its own.
#[cfg(not(target_arch = "wasm32"))]
pub fn init(mode: &str) -> Guard {
    load();
    // A run that starts with telemetry on was not opted out since.
    if !is_crash_reporter() && enabled() {
        let _ = std::fs::remove_file(off_marker());
    }
    // A build with a DSN posts straight to Sentry, as it always has; one
    // without goes through the endpoint that holds ours.
    let (dsn, through) = if let Some(dsn) = dsn() {
        (dsn, None)
    } else if let Some(url) = tunnel_url() {
        (TUNNEL_DSN.to_owned(), Some(url))
    } else {
        // A crash reporter must never fall through into the app.
        if is_crash_reporter() {
            std::process::exit(0);
        }
        return Guard { _client: None };
    };
    // `newera telemetry …` answers and exits: not a run of the app, so no
    // session, no timings and no crash reporter of its own.
    let app_run = mode != "cli";
    let secret = mcp_token();
    let mut options = sentry::ClientOptions::default();
    options.release = Some(concat!("newera@", env!("CARGO_PKG_VERSION")).into());
    options.environment = Some(
        if cfg!(debug_assertions) {
            "development"
        } else {
            "production"
        }
        .into(),
    );
    // No IP addresses, no hostnames: nobody's machine is named.
    options.send_default_pii = false;
    options.server_name = None;
    options.attach_stacktrace = true;
    let event_secret = secret.clone();
    options.before_send = Some(std::sync::Arc::new(move |mut event| {
        if !sending() || event.tags.contains_key(OFF_IN_THE_APP) || unwanted(&event) {
            return None;
        }
        scrub(&mut event, event_secret.as_deref());
        Some(event)
    }));
    options.before_breadcrumb = Some(std::sync::Arc::new(|crumb| {
        ENABLED.load(Ordering::Relaxed).then_some(crumb)
    }));
    options.before_send_log = Some(std::sync::Arc::new(move |mut log| {
        // An outdated build's logs go the way of its errors.
        if !ENABLED.load(Ordering::Relaxed) || outdated() {
            return None;
        }
        clean(&mut log.body, secret.as_deref());
        Some(log)
    }));
    // Whatever goes out — events, sessions, logs, timings — goes through the
    // switch first (see `gate.rs`).
    let inner: std::sync::Arc<dyn sentry::TransportFactory> = match through {
        Some(url) => std::sync::Arc::new(tunnel::Factory { url }),
        None => std::sync::Arc::new(sentry::transports::DefaultTransportFactory),
    };
    options.transport = Some(std::sync::Arc::new(gate::Factory { inner }));
    if app_run {
        // Release health: one session per run, marked crashed when it ends in
        // a panic, so each release has its crash-free rate.
        options.auto_session_tracking = true;
        options.session_mode = sentry::SessionMode::Application;
        // Every MCP tool call is timed (see `ToolCall`); there are few enough
        // to keep them all.
        options = options.traces_sample_rate(1.0);
        // In the reporter process the integration must be there whatever the
        // switch says now — it is what keeps that process from running the
        // app — and the switch is checked again before anything is sent.
        if enabled() || is_crash_reporter() {
            options = options.add_integration(crash_reporter());
        }
    }
    // Whether a newer release is out, asked once in the background: from then
    // on this build's errors stay here. The crash reporter asks too, before
    // it settles down to wait for a crash.
    if !cfg!(test) {
        std::thread::spawn(|| {
            if update::newer_release().is_some() {
                set_outdated();
            }
        });
    }
    let client = sentry::init((dsn, options));
    // Only the app's process gets here; a reporter that did is an error.
    if is_crash_reporter() {
        std::process::exit(0);
    }
    set_tag("mode", mode);
    Guard {
        _client: Some(client),
    }
}

/// Native crashes — a fault in a graphics driver, a stack overflow, an abort
/// — end the process before any panic handler runs. A second process, the
/// crash reporter, watches this one and writes a minidump when it dies.
///
/// It is this executable started again with the same arguments and
/// [`CRASH_REPORTER`] set; its standard streams are closed, so in `mcp` mode
/// it never touches the protocol on stdout and the client sees the end of
/// the stream when this process ends.
#[cfg(not(target_arch = "wasm32"))]
fn crash_reporter() -> sentry::integrations::minidump::MinidumpIntegration {
    sentry::integrations::minidump::MinidumpIntegration::new()
        .server_env_var(CRASH_REPORTER)
        .process_name("3D New Era AI crash reporter")
        .on_process(|command| {
            command
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());
        })
        .before_capture(|scope, _| scope.set_tag("crash", "native"))
        // A minidump is larger than a panic's report; give it the time.
        .flush_timeout(std::time::Duration::from_secs(15))
}

#[cfg(target_arch = "wasm32")]
pub fn init(_mode: &str) -> Guard {
    Guard {}
}

/// Tags every report from here on, e.g. with the GPU backend in use — the
/// crash reporter's too, so a native crash carries the same tags.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_tag(key: &str, value: &str) {
    sentry::configure_scope(|scope| scope.set_tag(key, value));
    sentry::with_integration(
        |reporter: &sentry::integrations::minidump::MinidumpIntegration, _| {
            reporter.set_tag(key.to_owned(), Some(value.to_owned()));
        },
    );
}

/// The timing of one MCP tool call: started when the call comes in,
/// finished with how it went. Only the tool's name is recorded.
pub struct ToolCall {
    #[cfg(not(target_arch = "wasm32"))]
    transaction: sentry::Transaction,
}

impl std::fmt::Debug for ToolCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolCall").finish_non_exhaustive()
    }
}

/// How a tool call ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// It answered.
    Ok,
    /// It refused what it was asked, and said why.
    Refused,
    /// It failed: a protocol error, not an answer.
    Failed,
}

impl ToolCall {
    /// Starts timing a call to `tool`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start(tool: &str) -> Self {
        let context = sentry::TransactionContext::new(tool, "mcp.tool");
        let transaction = sentry::start_transaction(context);
        transaction.set_tag("mcp.tool", tool);
        Self { transaction }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn start(_tool: &str) -> Self {
        Self {}
    }

    /// Ends the timing with how the call went.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn finish(self, outcome: Outcome) {
        self.transaction.set_status(match outcome {
            Outcome::Ok => sentry::protocol::SpanStatus::Ok,
            Outcome::Refused => sentry::protocol::SpanStatus::InvalidArgument,
            Outcome::Failed => sentry::protocol::SpanStatus::InternalError,
        });
        self.transaction.finish();
    }

    #[cfg(target_arch = "wasm32")]
    pub fn finish(self, _outcome: Outcome) {}
}

#[cfg(target_arch = "wasm32")]
pub fn set_tag(_key: &str, _value: &str) {}

/// Sends one event that says it is a test, and returns its id.
#[cfg(not(target_arch = "wasm32"))]
pub fn test_event() -> String {
    let id = sentry::capture_message("telemetry test", sentry::Level::Info);
    if let Some(client) = sentry::Hub::current().client() {
        client.flush(Some(std::time::Duration::from_secs(10)));
    }
    id.simple().to_string()
}

#[cfg(target_arch = "wasm32")]
pub fn test_event() -> String {
    String::new()
}

/// The MCP token of this run, to keep out of every report.
#[cfg(not(target_arch = "wasm32"))]
fn mcp_token() -> Option<String> {
    std::env::var("NEWERA_TOKEN").ok().filter(|t| !t.is_empty())
}

/// A note's title: the first line of what would help, cleaned before it is
/// cut to 120 characters, so a token that crosses the cut is not left half
/// there.
#[cfg(not(target_arch = "wasm32"))]
fn title(note: &Note, secret: Option<&str>) -> String {
    let mut first_line = note
        .would_help
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    clean(&mut first_line, secret);
    first_line.chars().take(120).collect()
}

/// The person's home folder, as text, when it is long enough to be worth
/// replacing.
#[cfg(not(target_arch = "wasm32"))]
fn home() -> Option<String> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()
        .map(|h| h.trim_end_matches(['/', '\\']).to_owned())
        .filter(|h| h.len() > 1)
}

/// Takes the MCP token out of a text, and the home folder out of the paths
/// in it (`/home/ana/plans/x.newera` becomes `~/plans/x.newera`), so neither
/// the token nor the account name leaves the machine.
#[cfg(not(target_arch = "wasm32"))]
fn clean(text: &mut String, secret: Option<&str>) {
    if let Some(secret) = secret
        && text.contains(secret)
    {
        *text = text.replace(secret, "[token]");
    }
    if let Some(home) = home()
        && text.contains(home.as_str())
    {
        *text = text.replace(home.as_str(), "~");
    }
}

/// Takes the MCP token and the home folder out of anything an event says.
#[cfg(not(target_arch = "wasm32"))]
fn scrub(event: &mut sentry::protocol::Event<'static>, secret: Option<&str>) {
    if let Some(message) = event.message.as_mut() {
        clean(message, secret);
    }
    if let Some(entry) = event.logentry.as_mut() {
        clean(&mut entry.message, secret);
    }
    for exception in &mut event.exception.values {
        if let Some(value) = exception.value.as_mut() {
            clean(value, secret);
        }
    }
    for crumb in &mut event.breadcrumbs.values {
        if let Some(message) = crumb.message.as_mut() {
            clean(message, secret);
        }
    }
    // A `feedback` note's fields ride as extra data, its tool as a tag, and
    // the start of what would help in the fingerprint.
    for value in event.extra.values_mut() {
        if let sentry::protocol::Value::String(text) = value {
            clean(text, secret);
        }
    }
    for value in event.tags.values_mut() {
        clean(value, secret);
    }
    let fingerprint: Vec<std::borrow::Cow<'static, str>> = event
        .fingerprint
        .iter()
        .map(|part| {
            let mut text = part.to_string();
            clean(&mut text, secret);
            text.into()
        })
        .collect();
    event.fingerprint = fingerprint.into();
    // The debug images name the executable's path, under the home folder
    // when the app was installed there; their ids and addresses stay.
    for image in &mut event.debug_meta.to_mut().images {
        match image {
            sentry::protocol::DebugImage::Symbolic(image) => {
                clean(&mut image.name, secret);
                if let Some(file) = image.debug_file.as_mut() {
                    clean(file, secret);
                }
            }
            sentry::protocol::DebugImage::Apple(image) => clean(&mut image.name, secret),
            _ => {}
        }
    }
}

/// A `tracing` layer that turns `error!` into reports and earlier `warn!` and
/// `info!` into their breadcrumbs. Inert while there is no reporter.
#[cfg(not(target_arch = "wasm32"))]
pub fn layer<S>() -> impl tracing_subscriber::Layer<S>
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    Reporter {
        errors: sentry::integrations::tracing::ErrorLayer::new(),
    }
}

/// The layer behind [`layer`]: every line goes through [`filter`], the
/// reports to Sentry's own error layer, the breadcrumbs made here so that a
/// line written through the `log` crate (egui-winit, wgpu-hal) is filed under
/// the target it was written with and not under `log`, the target `tracing`
/// hands it over with.
#[cfg(not(target_arch = "wasm32"))]
struct Reporter {
    errors: sentry::integrations::tracing::ErrorLayer,
}

#[cfg(not(target_arch = "wasm32"))]
impl<S> tracing_subscriber::Layer<S> for Reporter
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    fn on_event(&self, event: &tracing::Event<'_>, ctx: tracing_subscriber::layer::Context<'_, S>) {
        use tracing_log::NormalizeEvent as _;
        let normalized = event.normalized_metadata();
        let meta = normalized.as_ref().unwrap_or_else(|| event.metadata());
        let mut goes = filter(*meta.level(), meta.target());
        if goes == Goes::Ignore {
            return;
        }
        let mut message = Message::default();
        event.record(&mut message);
        if goes == Goes::Report
            && (a_step_of_the_gpu_fallback(meta.target(), message.0.as_deref())
                || a_session_the_client_left(meta.target(), message.0.as_deref()))
        {
            goes = Goes::Breadcrumb;
        }
        // Every line that is kept is also a log of its own, searchable in
        // Sentry with the ones around it, crash or no crash.
        if let Some(body) = &message.0 {
            log(*meta.level(), meta.target(), body);
        }
        match goes {
            Goes::Report => self.errors.on_event(event, ctx),
            Goes::Breadcrumb => {
                let crumb = sentry::Breadcrumb {
                    category: Some(meta.target().to_owned()),
                    ty: "log".into(),
                    level: match *meta.level() {
                        tracing::Level::ERROR => sentry::Level::Error,
                        tracing::Level::WARN => sentry::Level::Warning,
                        _ => sentry::Level::Info,
                    },
                    message: message.0,
                    ..sentry::Breadcrumb::default()
                };
                // The crash reporter keeps its own trail, for a native crash.
                sentry::with_integration(
                    |reporter: &sentry::integrations::minidump::MinidumpIntegration, _| {
                        reporter.add_breadcrumb(crumb.clone());
                    },
                );
                sentry::add_breadcrumb(crumb);
            }
            Goes::Ignore => {}
        }
    }
}

/// One line as a Sentry log, with the target it was written under.
#[cfg(not(target_arch = "wasm32"))]
fn log(level: tracing::Level, target: &str, body: &str) {
    let mut attributes = sentry::protocol::Map::new();
    attributes.insert(
        "logger.name".to_owned(),
        sentry::protocol::LogAttribute(target.into()),
    );
    sentry::Hub::current().capture_log(sentry::protocol::Log {
        level: match level {
            tracing::Level::ERROR => sentry::protocol::LogLevel::Error,
            tracing::Level::WARN => sentry::protocol::LogLevel::Warn,
            tracing::Level::INFO => sentry::protocol::LogLevel::Info,
            tracing::Level::DEBUG => sentry::protocol::LogLevel::Debug,
            tracing::Level::TRACE => sentry::protocol::LogLevel::Trace,
        },
        body: body.to_owned(),
        trace_id: None,
        timestamp: std::time::SystemTime::now(),
        severity_number: None,
        attributes,
    });
}

/// The `message` field of a line, as text, for its breadcrumb.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Message(Option<String>);

#[cfg(not(target_arch = "wasm32"))]
impl tracing::field::Visit for Message {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = Some(format!("{value:?}"));
        }
    }

    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "message" {
            self.0 = Some(value.to_owned());
        }
    }
}

/// Whether a line is eframe giving up on one graphics backend. The editor
/// then opens itself again on the next one (`newera_app::gpu`), and says so
/// in a report of its own only when none is left: each step was a report of
/// its own, a dozen from one machine whose GPU nothing opens.
#[cfg(not(target_arch = "wasm32"))]
fn a_step_of_the_gpu_fallback(target: &str, body: Option<&str>) -> bool {
    target.starts_with("eframe::native::run")
        && body.is_some_and(|b| b.starts_with("Exiting because of error: WGPU error"))
}

/// Whether a line is the MCP server answering a client about a session that
/// had already ended: the client hung up, or asked again after its session's
/// worker stopped. Nothing failed on this side, as with `rmcp::service`.
#[cfg(not(target_arch = "wasm32"))]
fn a_session_the_client_left(target: &str, body: Option<&str>) -> bool {
    target.starts_with("rmcp::transport")
        && body.is_some_and(|b| {
            b.contains("Session service terminated")
                || b.contains("connection closed: initialize request")
        })
}

/// What a log line becomes, by [`filter`].
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Goes {
    /// An error report of its own.
    Report,
    /// A breadcrumb on the next report.
    Breadcrumb,
    /// Nothing.
    Ignore,
}

/// Where a log line goes: `error!` is a report, `warn!` and `info!` are
/// breadcrumbs.
///
/// An error is a report when it is this app's, or comes from the few
/// libraries whose errors are the app failing: eframe (the window could not
/// start), egui-wgpu and wgpu (the GPU), rmcp (the MCP transport). Any other
/// library's error stays a breadcrumb: the clipboard of X11 or Wayland losing
/// its connection, the desktop's settings portal answering late, winit's
/// event loop on its way out — dozens of reports a week, none of them a fault
/// the app can fix. Among the libraries kept, some errors are not faults
/// either and stay breadcrumbs: the clipboard logs as an error a paste that
/// finds nothing it can read (an empty clipboard, an image where text was
/// asked); the MCP server, a client that hung up before its answer was sent
/// or while its session's worker was still talking to it;
/// wgpu, a Vulkan driver that fails to start, after which it tries the next
/// backend.
#[cfg(not(target_arch = "wasm32"))]
fn filter(level: tracing::Level, target: &str) -> Goes {
    const FAULTS: [&str; 6] = ["newera", "eframe", "egui_wgpu", "wgpu", "naga", "rmcp"];
    const NOT_FAULTS: [&str; 4] = [
        "egui_winit::clipboard",
        "rmcp::service",
        "rmcp::transport::worker",
        "wgpu_hal::vulkan::instance",
    ];
    let module = |prefix: &&str| {
        target
            .strip_prefix(*prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with("::") || rest.starts_with('_'))
    };
    match level {
        tracing::Level::ERROR if NOT_FAULTS.iter().any(|t| target.starts_with(t)) => {
            Goes::Breadcrumb
        }
        tracing::Level::ERROR if FAULTS.iter().any(module) => Goes::Report,
        tracing::Level::ERROR | tracing::Level::WARN | tracing::Level::INFO => Goes::Breadcrumb,
        _ => Goes::Ignore,
    }
}

/// A note about what could work better, from whoever is using the program —
/// an agent through MCP, typically.
///
/// Shaped like a written report of a friction, because a one-line complaint
/// gets fixed in a way that breaks something else: the fix needs the case
/// that produced it, the literal answer, what was true, and what already
/// works and has to stay working.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    /// `friction` (it worked, at a cost), `bug` (it answered wrong), `idea`.
    pub kind: String,
    /// The tool it is about, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// What the task was, and the situation in the plan.
    pub goal: String,
    /// The call made, with its arguments.
    pub tried: String,
    /// What came back, literally.
    pub got: String,
    /// What was true instead, and how that was found out.
    #[serde(default)]
    pub expected: String,
    /// What it cost: the detour, the extra calls, the wrong conclusion.
    #[serde(default)]
    pub cost: String,
    /// The change that would have shortened the way.
    pub would_help: String,
    /// What works today and must keep working with that change.
    #[serde(default)]
    pub must_keep: String,
}

impl Note {
    /// The report as text, one titled paragraph per part.
    pub fn text(&self) -> String {
        [
            ("Objetivo", &self.goal),
            ("Chamada", &self.tried),
            ("Resposta", &self.got),
            ("O que era verdade", &self.expected),
            ("Custo", &self.cost),
            ("Encurtaria", &self.would_help),
            ("Não pode piorar", &self.must_keep),
        ]
        .iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| format!("{k}: {}", v.trim()))
        .collect::<Vec<_>>()
        .join("\n\n")
    }
}

/// Where a note ended up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// Kept on this machine and sent to the project.
    Sent,
    /// Kept on this machine only: telemetry is off, or this build cannot send.
    Kept,
}

/// The file every note is appended to, sent or not.
pub fn notes_path() -> PathBuf {
    config_dir().join("notes.jsonl")
}

/// Keeps a note on this machine and, with telemetry on, sends it.
///
/// # Errors
/// When the note cannot be written locally; sending is best effort.
pub fn note(note: &Note) -> std::io::Result<Delivery> {
    let path = notes_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let line = serde_json::to_string(note).map_err(std::io::Error::other)?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    writeln!(file, "{line}")?;
    if !enabled() {
        return Ok(Delivery::Kept);
    }
    Ok(send(note))
}

#[cfg(not(target_arch = "wasm32"))]
fn send(note: &Note) -> Delivery {
    let Some(client) = sentry::Hub::current().client() else {
        return Delivery::Kept;
    };
    if !client.is_enabled() {
        return Delivery::Kept;
    }
    let title = title(note, mcp_token().as_deref());
    sentry::with_scope(
        |scope| {
            scope.set_tag("note.kind", &note.kind);
            if let Some(tool) = &note.tool {
                scope.set_tag("note.tool", tool);
            }
            for (key, value) in [
                ("goal", &note.goal),
                ("tried", &note.tried),
                ("got", &note.got),
                ("expected", &note.expected),
                ("cost", &note.cost),
                ("would_help", &note.would_help),
                ("must_keep", &note.must_keep),
            ] {
                scope.set_extra(key, value.clone().into());
            }
            scope.set_fingerprint(Some(&[
                "note",
                &note.kind,
                note.tool.as_deref().unwrap_or("-"),
                &title,
            ]));
        },
        || {
            sentry::capture_message(
                &format!("[{}] {title}\n\n{}", note.kind, note.text()),
                sentry::Level::Info,
            )
        },
    );
    Delivery::Sent
}

#[cfg(target_arch = "wasm32")]
fn send(_note: &Note) -> Delivery {
    Delivery::Kept
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A build a newer release replaced keeps its errors, but still sends
    /// notes; the crash reporter's socket failing in a sandbox is never sent.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn old_builds_and_sandboxed_sockets_send_nothing() {
        let error = sentry::protocol::Event {
            message: Some("panic: something".into()),
            ..Default::default()
        };
        let mut note = error.clone();
        note.tags.insert("note.kind".into(), "bug".into());
        let socket = sentry::protocol::Event {
            exception: vec![sentry::protocol::Exception {
                ty: "CreateServer".into(),
                value: Some(
                    "Failed to create server with socket name Path(\"C:\\\\Temp\\\\temp-socket-1\")"
                        .into(),
                ),
                ..Default::default()
            }]
            .into(),
            ..Default::default()
        };
        let mut quoted = sentry::protocol::Event {
            message: Some("got: CreateServer: Failed to create server …".into()),
            ..Default::default()
        };
        quoted.tags.insert("note.kind".into(), "bug".into());
        assert!(!unwanted(&quoted), "a note quoting it still goes");
        assert!(unwanted(&socket), "the sandboxed socket is never sent");
        let was = OUTDATED.swap(false, Ordering::Relaxed);
        assert!(!unwanted(&error));
        OUTDATED.store(true, Ordering::Relaxed);
        assert!(unwanted(&error), "an outdated build keeps its errors");
        assert!(!unwanted(&note), "a note is still sent");
        OUTDATED.store(was, Ordering::Relaxed);
    }

    /// Settings and notes go to a directory of the test's own.
    fn isolated() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("newera-telemetry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        use_config_dir(dir.join("3d-new-era-ai"));
        dir
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_empty_clipboard_is_a_breadcrumb_not_a_report() {
        use tracing::Level;
        assert_eq!(
            filter(Level::ERROR, "egui_winit::clipboard"),
            Goes::Breadcrumb
        );
        assert_eq!(filter(Level::ERROR, "rmcp::service"), Goes::Breadcrumb);
        assert_eq!(
            filter(Level::ERROR, "wgpu_hal::vulkan::instance"),
            Goes::Breadcrumb
        );
        assert_eq!(
            filter(Level::ERROR, "rmcp::transport::worker"),
            Goes::Breadcrumb,
            "a client that hung up (#229)"
        );
        assert_eq!(filter(Level::ERROR, "rmcp::transport"), Goes::Report);
        assert_eq!(filter(Level::ERROR, "eframe::native::run"), Goes::Report);
        assert_eq!(filter(Level::DEBUG, "newera_app"), Goes::Ignore);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_token_and_the_home_folder_never_leave() {
        let home = home().expect("a home folder in the test environment");
        let mut text = format!("cannot load texture {home}/plans/casa.png with tok-123");
        clean(&mut text, Some("tok-123"));
        assert_eq!(text, "cannot load texture ~/plans/casa.png with [token]");

        // Everywhere in an event: a feedback note's fields and the debug
        // images' paths too.
        let mut event = sentry::protocol::Event::default();
        event
            .extra
            .insert("tried".into(), "update(token=tok-123)".into());
        event.tags.insert("note.tool".into(), "tok-123".into());
        event.fingerprint = vec!["note".into(), "idea".into(), "use tok-123".into()].into();
        event
            .debug_meta
            .to_mut()
            .images
            .push(sentry::protocol::DebugImage::Symbolic(
                sentry::protocol::SymbolicDebugImage {
                    name: format!("{home}/.local/bin/newera"),
                    arch: None,
                    image_addr: 0_u64.into(),
                    image_size: 0,
                    image_vmaddr: 0_u64.into(),
                    id: sentry::types::DebugId::default(),
                    code_id: None,
                    debug_file: Some(format!("{home}/.local/bin/newera.debug")),
                },
            ));
        scrub(&mut event, Some("tok-123"));
        assert_eq!(event.extra["tried"], "update(token=[token])");
        assert_eq!(event.tags["note.tool"], "[token]");
        assert_eq!(event.fingerprint[2], "use [token]");
        let sentry::protocol::DebugImage::Symbolic(image) = &event.debug_meta.images[0] else {
            unreachable!()
        };
        assert_eq!(image.name, "~/.local/bin/newera");
        assert_eq!(
            image.debug_file.as_deref(),
            Some("~/.local/bin/newera.debug")
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_token_across_the_title_cut_is_removed_before_the_cut() {
        let token = "tok-0123456789abcdef";
        let note = Note {
            would_help: format!("{}{token} and more", "x".repeat(110)),
            ..Note::default()
        };
        let title = title(&note, Some(token));
        assert!(!title.contains("tok-0123"), "{title}");
        assert!(title.ends_with("[token] an"), "{title}");
        assert_eq!(title.chars().count(), 120);
    }

    /// The noise of #285: other libraries' errors that are no fault of the
    /// app stay breadcrumbs; the app's own, and the GPU's, are reports.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn only_the_apps_own_errors_and_the_gpus_are_reports() {
        use tracing::Level;
        for noise in [
            "arboard::platform::linux::x11",
            "sctk_adwaita::config",
            "winit::platform_impl::linux::wayland::event_loop",
            "winit::platform_impl::macos::event_handler",
            "smithay_clipboard",
        ] {
            assert_eq!(filter(Level::ERROR, noise), Goes::Breadcrumb, "{noise}");
        }
        for fault in [
            "newera_app::gpu",
            "newera",
            "newera_mcp::tools",
            "eframe::native::run",
            "egui_wgpu::winit",
            "wgpu_core::device",
            "wgpu::backend::wgpu_core",
            "naga::front",
        ] {
            assert_eq!(filter(Level::ERROR, fault), Goes::Report, "{fault}");
        }
        // A name that only begins like one of ours is not ours.
        assert_eq!(filter(Level::ERROR, "neweraish"), Goes::Breadcrumb);
        assert_eq!(filter(Level::WARN, "newera_app"), Goes::Breadcrumb);
    }

    /// eframe giving up on one backend is a step of the fallback, whose end
    /// `newera_app` reports once; eframe failing in any other way still is a
    /// report.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_backend_eframe_gives_up_on_is_a_step_not_a_report() {
        let run = "eframe::native::run";
        assert!(a_step_of_the_gpu_fallback(
            run,
            Some(
                "Exiting because of error: WGPU error: Failed to create surface for any enabled backend: {}"
            ),
        ));
        assert!(a_step_of_the_gpu_fallback(
            run,
            Some("Exiting because of error: WGPU error: No suitable graphics adapter found"),
        ));
        // Any other way the window fails to start is still the app failing.
        assert!(!a_step_of_the_gpu_fallback(
            run,
            Some("Exiting because of error: Winit error: os error"),
        ));
        assert!(!a_step_of_the_gpu_fallback(
            "newera_app",
            Some("Exiting because of error: WGPU error")
        ));
        assert!(!a_step_of_the_gpu_fallback(run, None));
    }

    /// A client asking about a session that ended is not a fault; the MCP
    /// server failing in any other way still is.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_session_the_client_left_is_not_a_report() {
        let http = "rmcp::transport::common::server_side_http";
        assert!(a_session_the_client_left(
            http,
            Some(
                "Internal server error when get session: Session error: Session service terminated"
            ),
        ));
        assert!(a_session_the_client_left(
            "rmcp::transport::streamable_http_server::tower",
            Some("Failed to serve session: connection closed: initialize request"),
        ));
        assert!(!a_session_the_client_left(
            http,
            Some("Internal server error when create session: bind")
        ));
        assert!(!a_session_the_client_left(
            "newera_mcp",
            Some("Session service terminated")
        ));
    }

    /// egui-winit, wgpu-hal and others log through the `log` crate, which
    /// reaches `tracing` under the target `log`: what decides is the target
    /// the line was written with.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_line_from_the_log_crate_is_judged_by_its_own_target() {
        use tracing_subscriber::layer::SubscriberExt as _;
        let log_line = |target: &str| {
            let subscriber = tracing_subscriber::registry().with(layer());
            tracing::subscriber::with_default(subscriber, || {
                tracing_log::format_trace(
                    &log::Record::builder()
                        .level(log::Level::Error)
                        .target(target)
                        .args(format_args!(
                            "Paste error: The clipboard contents were not available"
                        ))
                        .build(),
                )
                .unwrap();
            });
        };
        let events = sentry::test::with_captured_events(|| log_line("egui_winit::clipboard"));
        assert!(events.is_empty(), "{events:?}");
        let events = sentry::test::with_captured_events(|| log_line("eframe::native::run"));
        assert_eq!(events.len(), 1, "{events:?}");
        // The breadcrumb before a report names the target the line was
        // written with, not `log`.
        let events = sentry::test::with_captured_events(|| {
            log_line("egui_winit::clipboard");
            log_line("eframe::native::run");
        });
        assert_eq!(events.len(), 1, "{events:?}");
        let crumbs = &events[0].breadcrumbs.values;
        assert_eq!(crumbs.len(), 1, "{crumbs:?}");
        assert_eq!(crumbs[0].category.as_deref(), Some("egui_winit::clipboard"));
        assert_eq!(
            crumbs[0].message.as_deref(),
            Some("Paste error: The clipboard contents were not available")
        );
    }

    #[test]
    fn on_by_default_off_with_one_switch_kept_between_runs_and_notes_kept() {
        let dir = isolated();
        assert!(enabled(), "never chosen: on");

        set_enabled(false).unwrap();
        assert!(!enabled(), "applies at once");
        let saved = std::fs::read_to_string(dir.join("3d-new-era-ai/telemetry.json")).unwrap();
        assert!(saved.contains("false"), "{saved}");

        // Off, a note is kept here and not sent.
        let delivery = note(&Note {
            kind: "friction".into(),
            tool: Some("measure".into()),
            goal: "medir a passagem da lavanderia".into(),
            tried: "measure(axis=x, at=450)".into(),
            got: "[613,650,null] — livre".into(),
            would_help: "a sonda ler as chapas do vassoureiro".into(),
            ..Note::default()
        })
        .unwrap();
        assert_eq!(delivery, Delivery::Kept);
        let kept = std::fs::read_to_string(notes_path()).unwrap();
        assert!(
            kept.contains("vassoureiro") && kept.contains("\"tool\":\"measure\""),
            "{kept}"
        );

        set_enabled(true).unwrap();
        assert!(enabled());
        // Without a reporter running nothing can be sent, and saying so is
        // the honest answer.
        let delivery = note(&Note {
            kind: "idea".into(),
            goal: "repetir o arremate".into(),
            tried: "place(model=…)".into(),
            got: "arquivo não existe".into(),
            would_help: "copiar peça".into(),
            ..Note::default()
        })
        .unwrap();
        assert_eq!(delivery, Delivery::Kept);
        let _ = std::fs::remove_dir_all(dir);
    }
}
