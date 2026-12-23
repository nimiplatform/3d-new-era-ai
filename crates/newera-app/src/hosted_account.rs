//! The account behind the assistant's credits: signing in, keeping the
//! access token fresh, signing out, and reading the balance and the credits.
//!
//! One call at a time goes out in the background — a thread on the desktop,
//! an async task of the page in the browser — and the window reads what came
//! back every frame, as [`crate::assistant_run`] does for the assistant. One
//! at a time matters: a refresh token is spent when used, and two renewals
//! racing would present it twice, which revokes the whole session.
//!
//! Signing in on the desktop: the editor listens on `127.0.0.1` on a free
//! port, opens the system browser at the service's consent page, and takes
//! the code the browser brings back. In the browser: the consent page opens in
//! a new tab and comes back to the editor's own page, which hands the query
//! over through the page's storage and closes (see `web/editor/index.html`);
//! the tab that asked trades it for tokens.

use std::sync::{Arc, Mutex};

use eframe::egui;
use web_time::{Duration, Instant};

#[cfg(target_arch = "wasm32")]
use crate::hosted::Pkce;
use crate::hosted::{self, BASE, Balance, Call, Credits, Stored, TokenError, Tokens};

/// How long the editor waits for the person to sign in in the browser.
const SIGN_IN_WAIT: Duration = Duration::from_mins(10);

/// How old the balance in the header may get while the panel is open.
const BALANCE_AGE: Duration = Duration::from_secs(60);

/// How long the whole credits (the free photos with them) are taken as fresh:
/// the lighter balance is read in between.
const CREDITS_AGE: Duration = Duration::from_secs(180);

/// After a failed renewal, how long before trying again on its own.
const RETRY_AFTER: Duration = Duration::from_secs(30);

/// Where the browser's way back is handed from the page that received it to
/// the tab that asked (`web/editor/index.html` writes it).
#[cfg(target_arch = "wasm32")]
const CALLBACK_KEY: &str = "newera-hosted-callback";

/// Why a read for the account failed.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Failure {
    /// 401: the access token is no good.
    Unauthorized,
    Other(String),
}

/// What a call in the background came back with.
#[derive(Debug)]
enum Outcome {
    SignedIn(Stored),
    SignInFailed {
        why: String,
        /// The client id may be unknown to the service (its data was reset):
        /// the next sign-in registers again.
        forget_client: bool,
    },
    #[cfg(target_arch = "wasm32")]
    Registered {
        client_id: String,
        redirect_uri: String,
    },
    Refreshed(Tokens),
    RefreshFailed {
        signed_out: bool,
        why: String,
    },
    Balance(Result<Balance, Failure>),
    Credits(Result<Credits, Failure>),
    /// A call whose answer nobody needs (the revocation on signing out).
    Nothing,
}

type Slot = Arc<Mutex<Option<Outcome>>>;

fn take<T>(slot: &Arc<Mutex<Option<T>>>) -> Option<T> {
    slot.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
}

fn put<T>(slot: &Arc<Mutex<Option<T>>>, value: T) {
    *slot
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value);
}

/// The call in flight.
#[derive(Debug)]
struct Job {
    slot: Slot,
    /// The sign-in page, once the desktop's sign-in has it ready to open.
    open: Arc<Mutex<Option<String>>>,
    /// The person gave up on the sign-in.
    cancel: Arc<std::sync::atomic::AtomicBool>,
}

impl Job {
    fn new() -> Self {
        Self {
            slot: Arc::default(),
            open: Arc::default(),
            cancel: Arc::default(),
        }
    }
}

/// A sign-in started from the browser, waiting for the way back.
#[cfg(target_arch = "wasm32")]
#[derive(Debug)]
struct WebSignIn {
    pkce: Pkce,
    state: String,
    client_id: String,
    redirect_uri: String,
}

/// What an access token is, when the assistant asks for one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Fresh {
    /// Good for the next request.
    Ready(String),
    /// Being renewed: ask again in a moment.
    Waiting,
    /// Not signed in.
    Out,
    /// The renewal failed for a reason other than the session (network…).
    Failed(String),
}

/// Something the assistant reacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Happened {
    SignedIn,
    SignedOut,
}

/// The account, as the window holds it.
#[derive(Debug, Default)]
pub(crate) struct Account {
    loaded: bool,
    stored: Stored,
    job: Option<Job>,
    signing_in: Option<Instant>,
    /// The sign-in page, for a link when the browser did not open it.
    pub(crate) sign_in_url: Option<String>,
    pub(crate) balance: Option<Balance>,
    balance_at: Option<Instant>,
    /// When a balance last came back from the service.
    balance_seen: Option<Instant>,
    /// When the whole credits last came back.
    credits_at: Option<Instant>,
    pub(crate) credits: Option<Credits>,
    want_credits: bool,
    /// The last problem, for the panel.
    pub(crate) note: Option<String>,
    refresh_error: Option<String>,
    refresh_failed_at: Option<Instant>,
    /// 401s in a row on reads: a second one after a renewal means the session
    /// is gone.
    unauthorized: u8,
    #[cfg(target_arch = "wasm32")]
    web: Option<WebSignIn>,
}

impl Account {
    fn load(&mut self) {
        if !self.loaded {
            self.stored = hosted::load().unwrap_or_default();
            self.loaded = true;
        }
    }

    fn keep(&mut self) {
        if let Err(why) = hosted::save(&self.stored) {
            self.note = Some(crate::i18n::fill(
                "Não foi possível guardar a sessão: {}",
                &[&why],
            ));
        }
    }

    pub(crate) fn signed_in(&mut self) -> bool {
        self.load();
        self.stored.tokens.is_some()
    }

    pub(crate) fn signing_in(&self) -> bool {
        self.signing_in.is_some()
    }

    /// The access token for the next request, renewing it first when it is
    /// about to end.
    pub(crate) fn fresh(&mut self, ctx: &egui::Context) -> Fresh {
        self.load();
        let Some(tokens) = &self.stored.tokens else {
            return Fresh::Out;
        };
        if !tokens.needs_refresh(hosted::now()) {
            return Fresh::Ready(tokens.access.clone());
        }
        if self.job.is_none() {
            if let Some(why) = self.refresh_error.take() {
                return Fresh::Failed(why);
            }
            self.start_refresh(ctx);
        }
        Fresh::Waiting
    }

    /// The service refused the access token: the next call renews it first.
    pub(crate) fn expire_access(&mut self) {
        if let Some(tokens) = &mut self.stored.tokens {
            tokens.expires_at = 0;
        }
    }

    /// The service refused the session even after a renewal: it is
    /// forgotten here, and the person signs in again.
    pub(crate) fn refused(&mut self) {
        let _ = self.lost();
    }

    /// The balance is read again at the next chance (after a request spent
    /// some of it).
    pub(crate) fn stale_balance(&mut self) {
        self.balance_at = None;
    }

    /// Asks for the credits panel's data.
    pub(crate) fn want_credits(&mut self) {
        self.want_credits = true;
    }

    /// An account signed in with what the service would have said, for the
    /// pictures of the panel: no keychain, no network.
    #[cfg(test)]
    pub(crate) fn signed_in_for_test(credits: Option<Credits>) -> Self {
        Self {
            loaded: true,
            stored: Stored {
                client_id: "test".into(),
                redirect_uri: String::new(),
                tokens: Some(Tokens {
                    access: "a".into(),
                    refresh: "r".into(),
                    expires_at: u64::MAX,
                }),
            },
            balance: credits.as_ref().map(|c| Balance {
                credits: c.credits,
                enabled: c.ai_enabled,
            }),
            balance_at: Some(Instant::now()),
            balance_seen: credits.as_ref().map(|_| Instant::now()),
            credits,
            ..Self::default()
        }
    }

    /// Starts signing in.
    pub(crate) fn sign_in(&mut self, ctx: &egui::Context) {
        self.load();
        if self.job.is_some() || self.signing_in.is_some() {
            return;
        }
        self.note = None;
        self.sign_in_url = None;
        self.signing_in = Some(Instant::now());
        self.start_sign_in(ctx);
    }

    /// Gives up on the sign-in in progress.
    pub(crate) fn cancel_sign_in(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.signing_in = None;
        self.sign_in_url = None;
        #[cfg(target_arch = "wasm32")]
        {
            self.web = None;
        }
    }

    /// Forgets the session here and revokes it on the service.
    pub(crate) fn sign_out(&mut self, ctx: &egui::Context) {
        self.load();
        self.cancel_sign_in();
        if let Some(tokens) = self.stored.tokens.take() {
            // Revoking the refresh token takes everything that came from it.
            let job = spawn(hosted::revoke_call(BASE, &tokens.refresh), ctx, |_| {
                Outcome::Nothing
            });
            // Its answer is not waited for; a call in flight keeps going.
            if self.job.is_none() {
                self.job = Some(job);
            }
        }
        self.keep();
        self.balance = None;
        self.balance_at = None;
        self.credits = None;
        self.unauthorized = 0;
    }

    /// Reads what came back and starts what is due. `watching`: the balance
    /// is on screen and is kept fresh.
    pub(crate) fn tick(&mut self, ctx: &egui::Context, watching: bool) -> Option<Happened> {
        // The keychain is read once the panel needs it, not as the app opens:
        // on Linux it may ask to be unlocked.
        if watching {
            self.load();
        }
        let mut happened = None;
        let (url, outcome) = match &self.job {
            Some(job) => (take(&job.open), take(&job.slot)),
            None => (None, None),
        };
        if let Some(url) = url {
            ctx.open_url(egui::OpenUrl::new_tab(&url));
            self.sign_in_url = Some(url);
        }
        if let Some(outcome) = outcome {
            self.job = None;
            happened = self.apply(outcome, ctx);
        }
        #[cfg(target_arch = "wasm32")]
        self.poll_web_callback(ctx);
        if let Some(since) = self.signing_in {
            if since.elapsed() > SIGN_IN_WAIT && self.job.is_none() {
                self.cancel_sign_in();
                self.note =
                    Some(crate::i18n::tr("O tempo para entrar acabou. Tente de novo.").to_owned());
            } else {
                // The way back is looked for while nothing else moves.
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
        if self.job.is_none() && self.signing_in.is_none() && self.stored.tokens.is_some() {
            let stale = self.balance_at.is_none_or(|at| at.elapsed() > BALANCE_AGE);
            if self.want_credits || (watching && stale) {
                self.read(ctx);
            }
        }
        happened
    }

    /// Reads the credits (when asked) or else the balance, renewing the
    /// access token first if it is about to end.
    fn read(&mut self, ctx: &egui::Context) {
        let Some(tokens) = &self.stored.tokens else {
            return;
        };
        if tokens.needs_refresh(hosted::now()) {
            if self
                .refresh_failed_at
                .is_none_or(|at| at.elapsed() > RETRY_AFTER)
            {
                self.start_refresh(ctx);
            }
            return;
        }
        let access = tokens.access.clone();
        // The header needs what only the credits carry (where to buy, the
        // link code, the free photos): read once, then the lighter balance.
        let credits_stale = self.credits_at.is_none_or(|at| at.elapsed() > CREDITS_AGE);
        if self.want_credits || self.credits.is_none() || credits_stale {
            self.want_credits = false;
            // A failed read waits as long as a stale balance does.
            self.balance_at = Some(Instant::now());
            self.job = Some(spawn(
                hosted::get_call(format!("{BASE}/credits/v1"), &access),
                ctx,
                |answer| {
                    Outcome::Credits(
                        answered(answer)
                            .and_then(|body| hosted::read_credits(&body).map_err(Failure::Other)),
                    )
                },
            ));
        } else {
            self.balance_at = Some(Instant::now());
            self.job = Some(spawn(
                hosted::get_call(format!("{BASE}/ai/v1/balance"), &access),
                ctx,
                |answer| {
                    Outcome::Balance(
                        answered(answer)
                            .and_then(|body| hosted::read_balance(&body).map_err(Failure::Other)),
                    )
                },
            ));
        }
    }

    fn start_refresh(&mut self, ctx: &egui::Context) {
        // Another window or tab of the editor may have renewed the session
        // already, spending the refresh token held here: presenting it again
        // would revoke the whole session. What is kept is read first.
        if let Some(kept) = hosted::load()
            && kept.client_id == self.stored.client_id
            && let Some(newer) = kept.tokens
            && self
                .stored
                .tokens
                .as_ref()
                .is_some_and(|held| held.refresh != newer.refresh)
        {
            let fresh = !newer.needs_refresh(hosted::now());
            self.stored.tokens = Some(newer);
            if fresh {
                return;
            }
        }
        let Some(tokens) = &self.stored.tokens else {
            return;
        };
        self.refresh_error = None;
        let call = hosted::refresh_call(BASE, &self.stored.client_id, &tokens.refresh);
        self.job = Some(spawn(call, ctx, |answer| match answer {
            Err(why) => Outcome::RefreshFailed {
                signed_out: false,
                why,
            },
            Ok((status, body)) => match hosted::read_tokens(status, &body, hosted::now()) {
                Ok(tokens) => Outcome::Refreshed(tokens),
                Err(TokenError::Refused) => Outcome::RefreshFailed {
                    signed_out: true,
                    why: String::new(),
                },
                Err(TokenError::Other(why)) => Outcome::RefreshFailed {
                    signed_out: false,
                    why,
                },
            },
        }));
    }

    fn apply(&mut self, outcome: Outcome, ctx: &egui::Context) -> Option<Happened> {
        match outcome {
            Outcome::Nothing => {}
            Outcome::SignedIn(stored) => {
                self.stored = stored;
                self.keep();
                self.signing_in = None;
                self.sign_in_url = None;
                self.unauthorized = 0;
                self.balance_at = None;
                self.refresh_error = None;
                return Some(Happened::SignedIn);
            }
            Outcome::SignInFailed { why, forget_client } => {
                self.signing_in = None;
                self.sign_in_url = None;
                // Cancelled by the person: nothing to say.
                self.note = (!why.is_empty()).then_some(why);
                if forget_client {
                    self.stored.client_id.clear();
                    self.keep();
                }
            }
            #[cfg(target_arch = "wasm32")]
            Outcome::Registered {
                client_id,
                redirect_uri,
            } => {
                self.stored.client_id = client_id;
                self.stored.redirect_uri = redirect_uri;
                self.keep();
                if self.signing_in.is_some() {
                    self.open_web_sign_in(ctx);
                }
            }
            // Signed out while the renewal was out: it stays signed out.
            Outcome::Refreshed(tokens) => {
                if self.stored.tokens.is_some() {
                    self.stored.tokens = Some(tokens);
                    self.keep();
                }
                self.refresh_failed_at = None;
            }
            Outcome::RefreshFailed { signed_out, why } => {
                // Signed out meanwhile: nothing left to renew.
                self.stored.tokens.as_ref()?;
                if signed_out {
                    return Some(self.lost());
                }
                self.refresh_failed_at = Some(Instant::now());
                self.refresh_error = Some(why);
            }
            Outcome::Balance(answer) => match answer {
                Ok(balance) => {
                    self.balance = Some(balance);
                    self.balance_seen = Some(Instant::now());
                    self.unauthorized = 0;
                }
                Err(failure) => return self.failed(failure),
            },
            Outcome::Credits(answer) => match answer {
                Ok(credits) => {
                    self.balance = Some(Balance {
                        credits: credits.credits,
                        enabled: credits.ai_enabled,
                    });
                    self.balance_at = Some(Instant::now());
                    self.balance_seen = Some(Instant::now());
                    self.credits_at = Some(Instant::now());
                    self.credits = Some(credits);
                    self.unauthorized = 0;
                }
                Err(failure) => {
                    if failure == Failure::Unauthorized {
                        // Asked again once the token is renewed.
                        self.want_credits = true;
                    }
                    return self.failed(failure);
                }
            },
        }
        let _ = ctx;
        None
    }

    fn failed(&mut self, failure: Failure) -> Option<Happened> {
        match failure {
            Failure::Unauthorized => {
                self.unauthorized += 1;
                if self.unauthorized >= 2 {
                    return Some(self.lost());
                }
                self.expire_access();
            }
            Failure::Other(why) => {
                self.note = Some(crate::i18n::fill(
                    "Não foi possível ler os créditos: {}",
                    &[&why],
                ));
            }
        }
        None
    }

    /// When a balance last came back from the service.
    pub(crate) fn balance_seen(&self) -> Option<Instant> {
        self.balance_seen
    }

    /// Reads the whole credits again on the next frame.
    pub(crate) fn read_credits_soon(&mut self) {
        self.want_credits = true;
        self.balance_at = None;
    }

    /// The session is no longer good: it is forgotten, and the person signs
    /// in again.
    fn lost(&mut self) -> Happened {
        self.stored.tokens = None;
        self.keep();
        self.balance = None;
        self.credits = None;
        self.unauthorized = 0;
        self.note =
            Some(crate::i18n::tr("A sessão terminou. Entre de novo com a sua conta.").to_owned());
        Happened::SignedOut
    }

    /// Signing in on the desktop: everything in one thread, the browser
    /// opened from the window once the page is ready.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_sign_in(&mut self, ctx: &egui::Context) {
        let job = Job::new();
        let (slot, open, cancel) = (job.slot.clone(), job.open.clone(), job.cancel.clone());
        let client_id = self.stored.client_id.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let outcome = native::sign_in(client_id, &open, &cancel, &ctx);
            put(&slot, outcome);
            ctx.request_repaint();
        });
        self.job = Some(job);
    }

    /// Signing in from the browser: the client is registered for this page
    /// once, then the consent page opens in a new tab.
    #[cfg(target_arch = "wasm32")]
    fn start_sign_in(&mut self, ctx: &egui::Context) {
        let Some(redirect_uri) = web::redirect_uri() else {
            self.signing_in = None;
            self.note =
                Some(crate::i18n::tr("Esta página não consegue receber a entrada.").to_owned());
            return;
        };
        if self.stored.client_id.is_empty() || self.stored.redirect_uri != redirect_uri {
            self.register_web(ctx, redirect_uri);
        } else {
            self.open_web_sign_in(ctx);
        }
    }

    /// Avoid eager external OAuth registration on startup in Nimi local-first mode.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn prepare(&mut self, _ctx: &egui::Context) {
        self.load();
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// On the desktop the sign-in's own thread registers: nothing to do
    /// ahead but read what is kept.
    pub(crate) fn prepare(&mut self, _ctx: &egui::Context) {
        self.load();
    }

    #[cfg(target_arch = "wasm32")]
    fn register_web(&mut self, ctx: &egui::Context, redirect_uri: String) {
        let call = hosted::register_call(BASE, &redirect_uri);
        self.job = Some(spawn(call, ctx, move |answer| {
            match answer.and_then(|(status, body)| hosted::read_client_id(status, &body)) {
                Ok(client_id) => Outcome::Registered {
                    client_id,
                    redirect_uri,
                },
                Err(why) => Outcome::SignInFailed {
                    why: crate::i18n::fill("Não foi possível entrar: {}", &[&why]),
                    forget_client: false,
                },
            }
        }));
    }

    #[cfg(target_arch = "wasm32")]
    fn open_web_sign_in(&mut self, ctx: &egui::Context) {
        let pkce = Pkce::new();
        let state = hosted::new_state();
        let url = hosted::authorize_url(
            BASE,
            &self.stored.client_id,
            &self.stored.redirect_uri,
            &pkce.challenge,
            &state,
        );
        // A way back left from an older attempt carries another state, and
        // is never taken for this one.
        self.web = Some(WebSignIn {
            pkce,
            state,
            client_id: self.stored.client_id.clone(),
            redirect_uri: self.stored.redirect_uri.clone(),
        });
        ctx.open_url(egui::OpenUrl::new_tab(&url));
        self.sign_in_url = Some(url);
    }

    /// The way back, once the page that received it hands it over.
    #[cfg(target_arch = "wasm32")]
    fn poll_web_callback(&mut self, ctx: &egui::Context) {
        if self.job.is_some() || self.web.is_none() {
            return;
        }
        let Some(query) = web::peek_callback() else {
            return;
        };
        let Some(pending) = self.web.take() else {
            return;
        };
        let back = hosted::parse_callback(&query, &pending.state, BASE);
        // Taken only when it is this tab's: another tab's sign-in stays for
        // that tab to find.
        if back != Err(hosted::CallbackError::StateMismatch) {
            web::clear_callback();
        }
        match back {
            Ok(code) => {
                let call = hosted::code_call(
                    BASE,
                    &pending.client_id,
                    &code,
                    &pending.pkce.verifier,
                    &pending.redirect_uri,
                );
                let (client_id, redirect_uri) = (pending.client_id, pending.redirect_uri);
                self.job = Some(spawn(call, ctx, move |answer| {
                    exchanged(answer, client_id, redirect_uri)
                }));
            }
            // Another tab's sign-in: this one keeps waiting for its own.
            Err(hosted::CallbackError::StateMismatch) => self.web = Some(pending),
            Err(error) => {
                self.signing_in = None;
                self.sign_in_url = None;
                self.note = Some(callback_note(&error));
            }
        }
    }
}

/// What a read answered: the body of a 200, or why not.
fn answered(answer: Result<(u16, String), String>) -> Result<String, Failure> {
    match answer {
        Ok((200, body)) => Ok(body),
        Ok((401, _)) => Err(Failure::Unauthorized),
        Ok((status, _)) => Err(Failure::Other(format!("HTTP {status}"))),
        Err(why) => Err(Failure::Other(why)),
    }
}

/// The tokens the code was traded for, kept with the client they belong to.
fn exchanged(
    answer: Result<(u16, String), String>,
    client_id: String,
    redirect_uri: String,
) -> Outcome {
    let failed = |why: String, forget_client: bool| Outcome::SignInFailed {
        why: crate::i18n::fill("Não foi possível entrar: {}", &[&why]),
        forget_client,
    };
    match answer {
        Err(why) => failed(why, false),
        Ok((status, body)) => match hosted::read_tokens(status, &body, hosted::now()) {
            Ok(tokens) => Outcome::SignedIn(Stored {
                client_id,
                redirect_uri,
                tokens: Some(tokens),
            }),
            Err(TokenError::Refused) => failed("invalid_grant".to_owned(), true),
            Err(TokenError::Other(why)) => failed(why, false),
        },
    }
}

/// What to tell the person when the way back brought no code.
fn callback_note(error: &hosted::CallbackError) -> String {
    match error {
        hosted::CallbackError::Denied => {
            crate::i18n::tr("A entrada foi recusada no navegador.").to_owned()
        }
        hosted::CallbackError::Refused(why) => {
            crate::i18n::fill("Não foi possível entrar: {}", &[why])
        }
        hosted::CallbackError::StateMismatch
        | hosted::CallbackError::WrongIssuer
        | hosted::CallbackError::NoCode => {
            crate::i18n::fill("Não foi possível entrar: {}", &[&format!("{error:?}")])
        }
    }
}

/// Sends `call` in the background; `finish` turns the answer into what the
/// window reads.
fn spawn(
    call: Call,
    ctx: &egui::Context,
    finish: impl FnOnce(Result<(u16, String), String>) -> Outcome + Send + 'static,
) -> Job {
    let job = Job::new();
    let slot = job.slot.clone();
    let ctx = ctx.clone();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(move || {
        put(&slot, finish(native::send(&call)));
        ctx.request_repaint();
    });
    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(async move {
        put(&slot, finish(web::send(&call).await));
        ctx.request_repaint();
    });
    job
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::io::{Read as _, Write as _};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use eframe::egui;

    use super::{Outcome, SIGN_IN_WAIT, callback_note, exchanged, put};
    use crate::hosted::{self, BASE, Call, CallbackError, LOOPBACK, Pkce};

    /// One call, blocking. A redirect is not followed: it would carry the
    /// token wherever it points.
    pub(super) fn send(call: &Call) -> Result<(u16, String), String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        let sent = if call.post {
            let mut request = agent.post(&call.url);
            for (name, value) in &call.headers {
                request = request.header(*name, value);
            }
            request.send(call.body.as_deref().unwrap_or_default())
        } else {
            let mut request = agent.get(&call.url);
            for (name, value) in &call.headers {
                request = request.header(*name, value);
            }
            request.call()
        };
        let mut response = sent.map_err(|e| e.to_string())?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| e.to_string())?;
        Ok((status, body))
    }

    /// The whole sign-in: register once, listen, have the browser opened,
    /// take the code and trade it.
    pub(super) fn sign_in(
        mut client_id: String,
        open: &Arc<Mutex<Option<String>>>,
        cancel: &AtomicBool,
        ctx: &egui::Context,
    ) -> Outcome {
        let failed = |why: String| Outcome::SignInFailed {
            why: crate::i18n::fill("Não foi possível entrar: {}", &[&why]),
            forget_client: false,
        };
        let listener = match TcpListener::bind(("127.0.0.1", 0)) {
            Ok(listener) => listener,
            Err(e) => return failed(e.to_string()),
        };
        let port = match listener.local_addr() {
            Ok(address) => address.port(),
            Err(e) => return failed(e.to_string()),
        };
        let redirect_uri = format!("http://127.0.0.1:{port}/callback");
        if client_id.is_empty() {
            match send(&hosted::register_call(BASE, LOOPBACK))
                .and_then(|(status, body)| hosted::read_client_id(status, &body))
            {
                Ok(id) => client_id = id,
                Err(why) => return failed(why),
            }
        }
        let pkce = Pkce::new();
        let state = hosted::new_state();
        put(
            open,
            hosted::authorize_url(BASE, &client_id, &redirect_uri, &pkce.challenge, &state),
        );
        ctx.request_repaint();
        let code = match wait_for_code(&listener, &state, cancel) {
            Ok(code) => code,
            Err(Waited::Cancelled) => {
                return Outcome::SignInFailed {
                    why: String::new(),
                    forget_client: false,
                };
            }
            // A client the service no longer knows never comes back: the
            // next attempt registers again.
            Err(Waited::TimedOut) => {
                return Outcome::SignInFailed {
                    why: crate::i18n::tr("O tempo para entrar acabou. Tente de novo.").to_owned(),
                    forget_client: true,
                };
            }
            Err(Waited::Back(error)) => {
                return Outcome::SignInFailed {
                    why: callback_note(&error),
                    forget_client: false,
                };
            }
            Err(Waited::Io(why)) => return failed(why),
        };
        let call = hosted::code_call(BASE, &client_id, &code, &pkce.verifier, &redirect_uri);
        // Kept as the address registered, which matches any port.
        exchanged(send(&call), client_id, LOOPBACK.to_owned())
    }

    enum Waited {
        Cancelled,
        TimedOut,
        Back(CallbackError),
        Io(String),
    }

    /// Waits for the browser to come back with this sign-in's code.
    fn wait_for_code(
        listener: &TcpListener,
        state: &str,
        cancel: &AtomicBool,
    ) -> Result<String, Waited> {
        listener
            .set_nonblocking(true)
            .map_err(|e| Waited::Io(e.to_string()))?;
        let start = std::time::Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(Waited::Cancelled);
            }
            if start.elapsed() > SIGN_IN_WAIT {
                return Err(Waited::TimedOut);
            }
            match listener.accept() {
                Ok((stream, _)) => match answer(stream, state) {
                    Some(Ok(code)) => return Ok(code),
                    Some(Err(error)) => return Err(Waited::Back(error)),
                    None => {}
                },
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => return Err(Waited::Io(e.to_string())),
            }
        }
    }

    /// Reads one request to the listener and answers it with a page. `None`
    /// when it was not this sign-in's way back (another path, another
    /// state): the wait goes on.
    fn answer(mut stream: TcpStream, state: &str) -> Option<Result<String, CallbackError>> {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut head = Vec::new();
        let mut chunk = [0u8; 2048];
        while !head.windows(4).any(|w| w == b"\r\n\r\n") && head.len() < 16 * 1024 {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => head.extend_from_slice(&chunk[..n]),
            }
        }
        let head = String::from_utf8_lossy(&head);
        let target = head
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("GET "))
            .and_then(|rest| rest.split(' ').next())
            .unwrap_or_default();
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        if path != "/callback" {
            reply(&mut stream, "404 Not Found", "");
            return None;
        }
        let result = hosted::parse_callback(query, state, BASE);
        let text = match &result {
            Ok(_) => crate::i18n::tr("Pronto. Pode fechar esta aba e voltar ao 3D New Era AI."),
            Err(CallbackError::StateMismatch) => {
                reply(&mut stream, "400 Bad Request", "");
                return None;
            }
            Err(_) => {
                crate::i18n::tr("Não foi possível entrar. Volte ao 3D New Era AI e tente de novo.")
            }
        };
        reply(&mut stream, "200 OK", text);
        Some(result)
    }

    fn reply(stream: &mut TcpStream, status: &str, text: &str) {
        let body = format!(
            "<!doctype html><meta charset=\"utf-8\"><title>3D New Era AI</title>\
             <body style=\"font-family:sans-serif;margin:3em\"><p>{}</p></body>",
            text.replace('&', "&amp;").replace('<', "&lt;")
        );
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\n\
             content-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.flush();
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast as _;

    use crate::hosted::Call;

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    /// This page's address, without its query: where the browser comes back.
    pub(super) fn redirect_uri() -> Option<String> {
        let location = web_sys::window()?.location();
        let origin = location.origin().ok()?;
        let path = location.pathname().ok()?;
        Some(format!("{origin}{path}"))
    }

    /// The way back handed over by the page that received it, if any.
    pub(super) fn peek_callback() -> Option<String> {
        storage()?.get_item(super::CALLBACK_KEY).ok().flatten()
    }

    /// Takes the way back away, once the tab it belongs to has it.
    pub(super) fn clear_callback() {
        if let Some(storage) = storage() {
            let _ = storage.remove_item(super::CALLBACK_KEY);
        }
    }

    /// One call through the page's `fetch`.
    pub(super) async fn send(call: &Call) -> Result<(u16, String), String> {
        let told = |e: wasm_bindgen::JsValue| e.as_string().unwrap_or_else(|| format!("{e:?}"));
        let options = web_sys::RequestInit::new();
        options.set_method(if call.post { "POST" } else { "GET" });
        options.set_mode(web_sys::RequestMode::Cors);
        // A bearer token, never the site's cookie.
        options.set_credentials(web_sys::RequestCredentials::Omit);
        let headers = web_sys::Headers::new().map_err(told)?;
        for (name, value) in &call.headers {
            headers.set(name, value).map_err(told)?;
        }
        options.set_headers(&headers);
        if let Some(body) = &call.body {
            options.set_body(&wasm_bindgen::JsValue::from_str(body));
        }
        let request = web_sys::Request::new_with_str_and_init(&call.url, &options).map_err(told)?;
        let window = web_sys::window().ok_or("no window")?;
        let answer = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
            .await
            .map_err(|_| {
                crate::i18n::tr(
                    "o provedor não respondeu a esta página (rede, ou ele não aceita chamadas do navegador)",
                )
                .to_owned()
            })?;
        let response = answer
            .dyn_into::<web_sys::Response>()
            .map_err(|_| "the service answered something odd".to_owned())?;
        let text = wasm_bindgen_futures::JsFuture::from(response.text().map_err(told)?)
            .await
            .map_err(told)?
            .as_string()
            .unwrap_or_default();
        Ok((response.status(), text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tell_an_expired_token_from_other_failures() {
        assert_eq!(answered(Ok((200, "{}".into()))), Ok("{}".to_owned()));
        assert_eq!(
            answered(Ok((401, String::new()))),
            Err(Failure::Unauthorized)
        );
        assert_eq!(
            answered(Ok((503, String::new()))),
            Err(Failure::Other("HTTP 503".into()))
        );
    }

    /// A code the service no longer takes makes the next sign-in register
    /// again; the tokens are kept with the address registered.
    #[test]
    fn the_code_becomes_a_session() {
        let ok = exchanged(
            Ok((
                200,
                r#"{"access_token":"a","refresh_token":"r","expires_in":3600}"#.into(),
            )),
            "cid".into(),
            "http://127.0.0.1/callback".into(),
        );
        let Outcome::SignedIn(stored) = ok else {
            panic!("{ok:?}");
        };
        assert_eq!(stored.client_id, "cid");
        assert_eq!(stored.tokens.unwrap().refresh, "r");
        let refused = exchanged(
            Ok((400, r#"{"error":"invalid_grant"}"#.into())),
            "cid".into(),
            String::new(),
        );
        assert!(matches!(
            refused,
            Outcome::SignInFailed {
                forget_client: true,
                ..
            }
        ));
    }

    /// A first 401 on a read renews the access token before the next call,
    /// instead of signing the person out.
    #[test]
    fn a_first_refusal_renews_the_token() {
        let mut account = Account {
            loaded: true,
            stored: Stored {
                client_id: "cid".into(),
                redirect_uri: String::new(),
                tokens: Some(Tokens {
                    access: "a".into(),
                    refresh: "r".into(),
                    expires_at: u64::MAX,
                }),
            },
            ..Account::default()
        };
        assert_eq!(account.failed(Failure::Unauthorized), None);
        assert_eq!(account.unauthorized, 1);
        let tokens = account.stored.tokens.as_ref().unwrap();
        assert!(tokens.needs_refresh(hosted::now()));
        assert_eq!(tokens.refresh, "r", "the session is kept");
    }
}
