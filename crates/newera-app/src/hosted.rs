//! The assistant on the project's own credits: what signing in to the account
//! takes (OAuth 2.1 with PKCE S256, as `newera-cloud`'s `oauth.rs` serves
//! it), the session kept between runs, and what the credits panel reads.
//!
//! Everything here is plain data in and data out, the same on the desktop and
//! in the browser, so it is tested without a network. The calls themselves
//! go out from [`crate::hosted_account`].
//!
//! No token is ever printed: the types that hold one say only that they do.

use base64::Engine as _;
use serde_json::Value;
use sha2::Digest as _;

/// The project's service: sign-in, the assistant on credits and the credits.
pub(crate) const BASE: &str = "https://mcp.3dneweraai.com";

/// The one scope the service grants.
const SCOPE: &str = "newera";

/// How the editor names itself on the consent screen.
const CLIENT_NAME: &str = "3D New Era AI (editor)";

/// The entry the session is kept under, beside the providers' keys.
const ENTRY: &str = "hosted-session";

/// An access token this close to its end is renewed before it is used: a
/// request of the assistant takes a while, and its last call must still go.
const REFRESH_MARGIN_SECS: u64 = 300;

/// On the desktop, the address registered for the way back: the service
/// matches it on any port (RFC 8252), and each sign-in listens on a new one.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LOOPBACK: &str = "http://127.0.0.1/callback";

/// Seconds since 1970, from the system's clock.
pub(crate) fn now() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn b64url(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// `n` random bytes, as URL-safe text.
fn random(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    // With no randomness the sign-in cannot be safe: better none at all.
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    b64url(&bytes)
}

/// A fresh `state` for one sign-in: what comes back must carry it.
pub(crate) fn new_state() -> String {
    random(16)
}

/// The proof that the code is redeemed by whoever asked for it (RFC 7636):
/// the verifier stays here, its S256 challenge goes to the browser.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Pkce {
    pub(crate) verifier: String,
    pub(crate) challenge: String,
}

impl std::fmt::Debug for Pkce {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pkce")
            .field("challenge", &self.challenge)
            .finish_non_exhaustive()
    }
}

impl Pkce {
    /// A new verifier: 32 random bytes, 43 characters.
    pub(crate) fn new() -> Self {
        Self::from_verifier(random(32))
    }

    fn from_verifier(verifier: String) -> Self {
        let challenge = b64url(&sha2::Sha256::digest(verifier.as_bytes()));
        Self {
            verifier,
            challenge,
        }
    }
}

/// The page the person signs in and allows the editor on.
pub(crate) fn authorize_url(
    base: &str,
    client_id: &str,
    redirect_uri: &str,
    challenge: &str,
    state: &str,
) -> String {
    let mut url = url::Url::parse(&format!("{base}/oauth/authorize")).expect("a fixed address");
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("scope", SCOPE)
        .append_pair("state", state);
    url.into()
}

/// Why the way back from the browser brings no code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CallbackError {
    /// The person pressed "Deny".
    Denied,
    /// The service refused the request, and said why.
    Refused(String),
    /// Not the sign-in this editor started: dropped.
    StateMismatch,
    /// Signed by another server than the one asked.
    WrongIssuer,
    NoCode,
}

/// The code in the query the browser came back with (`?code=…&state=…`),
/// once its `state` is the one sent and its issuer, when named, is ours.
pub(crate) fn parse_callback(
    query: &str,
    expected_state: &str,
    issuer: &str,
) -> Result<String, CallbackError> {
    let query = query.trim_start_matches('?');
    let mut code = None;
    let mut state = None;
    let mut error = None;
    let mut iss = None;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        match &*key {
            "code" => code = Some(value.into_owned()),
            "state" => state = Some(value.into_owned()),
            "error" => error = Some(value.into_owned()),
            "iss" => iss = Some(value.into_owned()),
            _ => {}
        }
    }
    // An answer to another sign-in, error or not, is not ours to act on.
    if expected_state.is_empty() || state.as_deref() != Some(expected_state) {
        return Err(CallbackError::StateMismatch);
    }
    if iss.is_some_and(|i| i.trim_end_matches('/') != issuer.trim_end_matches('/')) {
        return Err(CallbackError::WrongIssuer);
    }
    match error.as_deref() {
        Some("access_denied") => return Err(CallbackError::Denied),
        Some(other) => return Err(CallbackError::Refused(other.to_owned())),
        None => {}
    }
    code.filter(|c| !c.is_empty()).ok_or(CallbackError::NoCode)
}

/// The account's tokens: the access token lasts an hour, the refresh token
/// 30 days and is spent on each renewal.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Tokens {
    pub(crate) access: String,
    pub(crate) refresh: String,
    /// When the access token stops working, seconds since 1970.
    pub(crate) expires_at: u64,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tokens")
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

impl Tokens {
    /// Whether the access token must be renewed before the next call.
    pub(crate) fn needs_refresh(&self, now: u64) -> bool {
        self.access.is_empty() || now.saturating_add(REFRESH_MARGIN_SECS) >= self.expires_at
    }
}

/// What is kept between runs: the client this editor registered as, where
/// the browser comes back to, and the account's tokens while signed in.
#[derive(Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stored {
    pub(crate) client_id: String,
    pub(crate) redirect_uri: String,
    #[serde(default)]
    pub(crate) tokens: Option<Tokens>,
}

impl std::fmt::Debug for Stored {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stored")
            .field("client_id", &self.client_id)
            .field("redirect_uri", &self.redirect_uri)
            .field("signed_in", &self.tokens.is_some())
            .finish()
    }
}

/// The session kept, if any: in the keychain (or its private file) on the
/// desktop, in the page's storage in the browser.
pub(crate) fn load() -> Option<Stored> {
    serde_json::from_str(&crate::assistant_keys::load(ENTRY)?).ok()
}

pub(crate) fn save(stored: &Stored) -> Result<(), String> {
    let text = serde_json::to_string(stored).map_err(|e| e.to_string())?;
    crate::assistant_keys::save(ENTRY, &text).map(|_| ())
}

/// One HTTP call, as data.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Call {
    pub(crate) post: bool,
    pub(crate) url: String,
    pub(crate) headers: Vec<(&'static str, String)>,
    pub(crate) body: Option<String>,
}

impl std::fmt::Debug for Call {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Call")
            .field("post", &self.post)
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

fn form(pairs: &[(&str, &str)]) -> Call {
    let body = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish();
    Call {
        post: true,
        url: String::new(),
        headers: vec![(
            "content-type",
            "application/x-www-form-urlencoded".to_owned(),
        )],
        body: Some(body),
    }
}

/// Registers the editor as a public client, once (RFC 7591).
pub(crate) fn register_call(base: &str, redirect_uri: &str) -> Call {
    let body = serde_json::json!({
        "client_name": CLIENT_NAME,
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
        "scope": SCOPE,
    });
    Call {
        post: true,
        url: format!("{base}/oauth/register"),
        headers: vec![("content-type", "application/json".to_owned())],
        body: Some(body.to_string()),
    }
}

/// Trades the code from the browser, with its verifier, for tokens.
pub(crate) fn code_call(
    base: &str,
    client_id: &str,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
) -> Call {
    let mut call = form(&[
        ("grant_type", "authorization_code"),
        ("code", code),
        ("code_verifier", verifier),
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
    ]);
    call.url = format!("{base}/oauth/token");
    call
}

/// Trades the refresh token for new tokens (it is spent: the new one is kept).
pub(crate) fn refresh_call(base: &str, client_id: &str, refresh: &str) -> Call {
    let mut call = form(&[
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh),
        ("client_id", client_id),
    ]);
    call.url = format!("{base}/oauth/token");
    call
}

/// Revokes the refresh token and what came from it, on signing out.
pub(crate) fn revoke_call(base: &str, token: &str) -> Call {
    let mut call = form(&[("token", token)]);
    call.url = format!("{base}/oauth/revoke");
    call
}

/// A read for the signed-in account.
pub(crate) fn get_call(url: String, access: &str) -> Call {
    Call {
        post: false,
        url,
        headers: vec![("authorization", format!("Bearer {access}"))],
        body: None,
    }
}

/// What the service said, for a message: its `error_description`, or the
/// status.
fn said(status: u16, body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| {
            v.get("error_description")
                .or_else(|| v.get("error"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| format!("HTTP {status}"))
}

/// The `client_id` the registration gave.
pub(crate) fn read_client_id(status: u16, body: &str) -> Result<String, String> {
    if !(200..300).contains(&status) {
        return Err(said(status, body));
    }
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v.get("client_id")?.as_str().map(str::to_owned))
        .filter(|id| !id.is_empty())
        .ok_or_else(|| "the registration came back without a client_id".to_owned())
}

/// Why no tokens came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenError {
    /// The code or refresh token is no good (spent, expired, revoked): the
    /// person signs in again.
    Refused,
    /// Anything else (network, the service away): trying later may work.
    Other(String),
}

/// The tokens the token endpoint gave, `now` being when it answered.
pub(crate) fn read_tokens(status: u16, body: &str, now: u64) -> Result<Tokens, TokenError> {
    if status == 400 || status == 401 {
        let v: Value = serde_json::from_str(body).unwrap_or_default();
        if matches!(
            v.get("error").and_then(Value::as_str),
            Some("invalid_grant" | "invalid_client" | "unauthorized_client")
        ) {
            return Err(TokenError::Refused);
        }
    }
    if status != 200 {
        return Err(TokenError::Other(said(status, body)));
    }
    let v: Value = serde_json::from_str(body).map_err(|e| TokenError::Other(e.to_string()))?;
    let text = |field: &str| {
        v.get(field)
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| TokenError::Other(format!("the answer has no {field}")))
    };
    Ok(Tokens {
        access: text("access_token")?,
        refresh: text("refresh_token")?,
        expires_at: now + v.get("expires_in").and_then(Value::as_u64).unwrap_or(3600),
    })
}

/// The balance line of the assistant's header (`GET /ai/v1/balance`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Balance {
    /// Whole credits, as the person sees them.
    pub(crate) credits: i64,
    /// Whether the assistant on credits is on.
    pub(crate) enabled: bool,
}

pub(crate) fn read_balance(body: &str) -> Result<Balance, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    Ok(Balance {
        credits: v
            .get("credits")
            .and_then(Value::as_i64)
            .ok_or("the balance has no credits")?,
        enabled: v.get("enabled").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// One line of the statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// When, UTC, RFC 3339.
    pub(crate) at: String,
    /// `ai`, `grant`, `purchase`, `expire`, `render_photo`…
    pub(crate) what: String,
    /// `plan` or `topup`.
    pub(crate) bucket: String,
    /// Milli-credits: positive came in, negative went out.
    pub(crate) milli: i64,
}

/// What a render costs, shown before it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenderPrice {
    pub(crate) item: String,
    pub(crate) quality: String,
    pub(crate) max_pixels: u64,
    pub(crate) credits: u64,
}

/// The credits panel (`GET /credits/v1`), its fields named as the service
/// names them.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_field_names)]
pub(crate) struct Credits {
    pub(crate) credits: i64,
    pub(crate) plan: i64,
    pub(crate) topup: i64,
    /// Newest first.
    pub(crate) statement: Vec<Entry>,
    pub(crate) prices_version: String,
    pub(crate) renders: Vec<RenderPrice>,
    pub(crate) ai_enabled: bool,
    /// Where credits are bought, and the code that ties a payment to this
    /// account.
    pub(crate) buy: Buy,
    /// The free cloud photos, when the service says.
    pub(crate) free_photos: Option<FreePhotos>,
}

impl Credits {
    /// What a good cloud photo costs once the free ones are spent, when the
    /// price table lists it.
    pub(crate) fn photo_price(&self) -> Option<u64> {
        self.renders
            .iter()
            .find(|r| r.item == "photo" && r.quality == "good")
            .map(|r| r.credits)
    }
}

/// Where credits are bought (Buy Me a Coffee), as `/credits/v1` gives it.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Buy {
    pub(crate) membership_url: String,
    pub(crate) extras_url: String,
    /// `NE-XXXXXXXX`: pasted in the payment's note when the buyer's email is
    /// not the account's.
    pub(crate) link_code: String,
    pub(crate) memberships: Vec<Offer>,
    pub(crate) packages: Vec<Offer>,
}

/// A membership or a credit pack.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Offer {
    /// `month` or `year`, for a membership; empty for a pack.
    pub(crate) period: String,
    pub(crate) usd: f64,
    pub(crate) credits: i64,
}

/// Where the account stands on the free cloud photos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FreePhotos {
    pub(crate) used: u64,
    pub(crate) quota: u64,
}

impl FreePhotos {
    pub(crate) fn left(self) -> u64 {
        self.quota.saturating_sub(self.used)
    }
}

/// How many cloud photos a new account gets free, for the sign-in card
/// (before there is an account to ask).
pub(crate) const FREE_CLOUD_PHOTOS: u64 = 20;

/// Where Pro is bought when the service did not say (an older service).
const MEMBERSHIP_URL: &str = "https://buymeacoffee.com/leandrodaf/membership";
/// Where credit packs are bought when the service did not say.
const EXTRAS_URL: &str = "https://buymeacoffee.com/leandrodaf/extras";

impl Buy {
    pub(crate) fn membership_url(&self) -> &str {
        if self.membership_url.is_empty() {
            MEMBERSHIP_URL
        } else {
            &self.membership_url
        }
    }

    pub(crate) fn extras_url(&self) -> &str {
        if self.extras_url.is_empty() {
            EXTRAS_URL
        } else {
            &self.extras_url
        }
    }

    /// The memberships, or the published ones when the service listed none:
    /// Pro at US$ 15 a month or US$ 150 a year.
    pub(crate) fn memberships(&self) -> Vec<Offer> {
        if !self.memberships.is_empty() {
            return self.memberships.clone();
        }
        [("month", 15.0), ("year", 150.0)]
            .map(|(period, usd)| Offer {
                period: period.to_owned(),
                usd,
                credits: 0,
            })
            .to_vec()
    }

    /// The credit packs, or the published ones when the service listed
    /// none: 1,000 credits for US$ 10 and 2,100 for US$ 20.
    pub(crate) fn packages(&self) -> Vec<Offer> {
        if !self.packages.is_empty() {
            return self.packages.clone();
        }
        [(10.0, 1000), (20.0, 2100)]
            .map(|(usd, credits)| Offer {
                period: String::new(),
                usd,
                credits,
            })
            .to_vec()
    }
}

/// Dollars as a price tag: `15`, `9,90` (with the language's decimal mark).
pub(crate) fn usd_text(usd: f64, comma: bool) -> String {
    let text = if (usd - usd.round()).abs() < 0.005 {
        format!("{usd:.0}")
    } else {
        format!("{usd:.2}")
    };
    if comma { text.replace('.', ",") } else { text }
}

/// A whole number with the language's thousands mark: `1.000`, `1,000`.
pub(crate) fn thousands(n: i64, comma: bool) -> String {
    let digits = n.unsigned_abs().to_string();
    let mark = if comma { '.' } else { ',' };
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(mark);
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

fn read_buy(v: Option<&Value>) -> Buy {
    let Some(v) = v else {
        return Buy::default();
    };
    let text = |v: &Value, field: &str| {
        v.get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let offers = |field: &str| -> Vec<Offer> {
        v.get(field)
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .map(|o| Offer {
                        period: text(o, "period"),
                        usd: o.get("usd").and_then(Value::as_f64).unwrap_or(0.0),
                        credits: o.get("credits").and_then(Value::as_i64).unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    Buy {
        membership_url: https_only(text(v, "membership_url")),
        extras_url: https_only(text(v, "extras_url")),
        link_code: text(v, "link_code"),
        memberships: offers("memberships"),
        packages: offers("packages"),
    }
}

/// A page to open in the browser only when it is `https`; anything else is
/// dropped and the published page opens instead.
fn https_only(url: String) -> String {
    if url.starts_with("https://") {
        url
    } else {
        String::new()
    }
}

pub(crate) fn read_credits(body: &str) -> Result<Credits, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let int = |v: &Value, field: &str| v.get(field).and_then(Value::as_i64).unwrap_or(0);
    let text = |v: &Value, field: &str| {
        v.get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let list = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
    let mut statement: Vec<Entry> = list(v.get("statement"))
        .iter()
        .map(|e| Entry {
            at: text(e, "at"),
            what: text(e, "what"),
            bucket: text(e, "bucket"),
            milli: int(e, "milli"),
        })
        .collect();
    // The service sends it newest first; a stable sort keeps its order
    // among lines of the same second.
    statement.sort_by(|a, b| b.at.cmp(&a.at));
    let prices = v.get("prices");
    let renders = list(prices.and_then(|p| p.get("renders")))
        .iter()
        .map(|r| RenderPrice {
            item: text(r, "item"),
            quality: text(r, "quality"),
            max_pixels: r.get("max_pixels").and_then(Value::as_u64).unwrap_or(0),
            credits: r.get("credits").and_then(Value::as_u64).unwrap_or(0),
        })
        .collect();
    Ok(Credits {
        credits: v
            .get("credits")
            .and_then(Value::as_i64)
            .ok_or("the answer has no credits")?,
        plan: int(&v, "plan"),
        topup: int(&v, "topup"),
        statement,
        prices_version: prices.map(|p| text(p, "version")).unwrap_or_default(),
        renders,
        ai_enabled: v
            .get("ai_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        buy: read_buy(v.get("buy")),
        free_photos: v.get("free_photos").and_then(|f| {
            Some(FreePhotos {
                used: f.get("used")?.as_u64()?,
                quota: f.get("quota")?.as_u64()?,
            })
        }),
    })
}

/// The friendly name of a statement line.
pub(crate) fn what_label(what: &str) -> String {
    match what {
        "ai" => crate::i18n::tr("Assistente de IA"),
        "grant" => crate::i18n::tr("Créditos concedidos"),
        "purchase" => crate::i18n::tr("Compra de créditos"),
        "expire" => crate::i18n::tr("Créditos vencidos"),
        "render_photo" => crate::i18n::tr("Foto renderizada"),
        "render_video" => crate::i18n::tr("Vídeo renderizado"),
        "adjust" => crate::i18n::tr("Ajuste"),
        other => return other.to_owned(),
    }
    .to_owned()
}

/// What a render is, for the price table.
pub(crate) fn render_label(price: &RenderPrice) -> String {
    let item = match price.item.as_str() {
        "photo" => crate::i18n::tr("Foto"),
        "video_second" => crate::i18n::tr("Vídeo, por segundo"),
        other => other,
    };
    let quality = match price.quality.as_str() {
        "draft" => crate::i18n::tr("rascunho"),
        "good" => crate::i18n::tr("boa"),
        "max" | "best" => crate::i18n::tr("máxima"),
        other => other,
    };
    format!("{item} · {quality}")
}

/// Milli-credits as credits with their sign, decimals only when there are
/// any: `+100`, `−1.25` (with the language's decimal mark).
pub(crate) fn milli_text(milli: i64, comma: bool) -> String {
    let sign = if milli < 0 { "−" } else { "+" };
    let abs = milli.unsigned_abs();
    let whole = abs / 1000;
    let rest = abs % 1000;
    if rest == 0 {
        return format!("{sign}{whole}");
    }
    let decimals = format!("{rest:03}");
    let decimals = decimals.trim_end_matches('0');
    let mark = if comma { ',' } else { '.' };
    format!("{sign}{whole}{mark}{decimals}")
}

/// What went wrong with a request on credits, read from the error the
/// session ended with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trouble {
    /// 402: the balance does not cover the request.
    NoCredits,
    /// 401: the session is no longer good.
    SignIn,
    /// 503: the assistant on credits is switched off.
    Off,
    /// 503: it reached its limit for today, for everyone.
    Cap,
}

pub(crate) fn trouble(error: &str) -> Option<Trouble> {
    let e = error.to_ascii_lowercase();
    if e.contains("http 402") || e.contains("insufficient_credits") || e.contains("out of credits")
    {
        Some(Trouble::NoCredits)
    } else if e.contains("http 401") {
        Some(Trouble::SignIn)
    } else if e.contains("hosted_cap") {
        Some(Trouble::Cap)
    } else if e.contains("http 503") || e.contains("hosted_disabled") || e.contains("not enabled") {
        Some(Trouble::Off)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 7636, appendix B: the verifier's S256 challenge.
    #[test]
    fn the_challenge_is_s256_of_the_verifier() {
        let p = Pkce::from_verifier("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".to_owned());
        assert_eq!(p.challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let fresh = Pkce::new();
        // 32 bytes make 43 characters, what the service asks of a challenge.
        assert_eq!(fresh.verifier.len(), 43);
        assert_eq!(fresh.challenge.len(), 43);
        assert!(
            fresh
                .verifier
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );
        assert_ne!(Pkce::new().verifier, fresh.verifier);
        assert!(!format!("{fresh:?}").contains(&fresh.verifier));
    }

    #[test]
    fn the_authorize_url_carries_the_request() {
        let url = authorize_url(
            BASE,
            "cid",
            "http://127.0.0.1:5123/callback",
            "chal",
            "st&te",
        );
        let parsed = url::Url::parse(&url).unwrap();
        assert_eq!(parsed.host_str(), Some("mcp.3dneweraai.com"));
        assert_eq!(parsed.path(), "/oauth/authorize");
        let q: std::collections::HashMap<String, String> =
            parsed.query_pairs().into_owned().collect();
        assert_eq!(q["response_type"], "code");
        assert_eq!(q["client_id"], "cid");
        assert_eq!(q["redirect_uri"], "http://127.0.0.1:5123/callback");
        assert_eq!(q["code_challenge"], "chal");
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["scope"], "newera");
        assert_eq!(q["state"], "st&te", "encoded, and read back whole");
    }

    #[test]
    fn the_way_back_gives_the_code_only_for_our_state() {
        assert_eq!(
            parse_callback(
                "?code=abc&state=s1&iss=https%3A%2F%2Fmcp.3dneweraai.com",
                "s1",
                BASE
            ),
            Ok("abc".to_owned())
        );
        assert_eq!(
            parse_callback("code=abc&state=s1", "s1", BASE),
            Ok("abc".to_owned())
        );
        assert_eq!(
            parse_callback("?code=abc&state=other", "s1", BASE),
            Err(CallbackError::StateMismatch)
        );
        assert_eq!(
            parse_callback("?code=abc", "s1", BASE),
            Err(CallbackError::StateMismatch)
        );
        assert_eq!(
            parse_callback("?code=abc&state=", "", BASE),
            Err(CallbackError::StateMismatch),
            "no sign-in started: nothing is taken"
        );
        assert_eq!(
            parse_callback("?error=access_denied&state=other", "s1", BASE),
            Err(CallbackError::StateMismatch),
            "even an error must be ours"
        );
        assert_eq!(
            parse_callback("?error=access_denied&state=s1", "s1", BASE),
            Err(CallbackError::Denied)
        );
        assert_eq!(
            parse_callback("?error=invalid_scope&state=s1", "s1", BASE),
            Err(CallbackError::Refused("invalid_scope".into()))
        );
        assert_eq!(
            parse_callback(
                "?code=abc&state=s1&iss=https%3A%2F%2Fevil.example",
                "s1",
                BASE
            ),
            Err(CallbackError::WrongIssuer)
        );
        assert_eq!(
            parse_callback("?state=s1", "s1", BASE),
            Err(CallbackError::NoCode)
        );
    }

    #[test]
    fn the_access_token_is_renewed_before_it_ends() {
        let t = Tokens {
            access: "a".into(),
            refresh: "r".into(),
            expires_at: 10_000,
        };
        assert!(!t.needs_refresh(10_000 - REFRESH_MARGIN_SECS - 1));
        assert!(t.needs_refresh(10_000 - REFRESH_MARGIN_SECS));
        assert!(t.needs_refresh(10_000));
        assert!(t.needs_refresh(20_000));
        let spent = Tokens {
            access: String::new(),
            ..t
        };
        assert!(spent.needs_refresh(0), "an access token taken back");
    }

    #[test]
    fn tokens_are_read_and_never_printed() {
        let body = r#"{"access_token":"acc-secret","token_type":"Bearer","expires_in":3600,"refresh_token":"ref-secret","scope":"newera"}"#;
        let t = read_tokens(200, body, 1_000).unwrap();
        assert_eq!(t.access, "acc-secret");
        assert_eq!(t.refresh, "ref-secret");
        assert_eq!(t.expires_at, 4_600);
        let stored = Stored {
            client_id: "cid".into(),
            redirect_uri: "r".into(),
            tokens: Some(t.clone()),
        };
        let shown = format!("{t:?} {stored:?}");
        assert!(!shown.contains("secret"), "{shown}");
        assert_eq!(
            read_tokens(
                400,
                r#"{"error":"invalid_grant","error_description":"spent"}"#,
                0
            ),
            Err(TokenError::Refused)
        );
        assert_eq!(
            read_tokens(503, "busy", 0),
            Err(TokenError::Other("HTTP 503".into()))
        );
        assert!(matches!(
            read_tokens(200, r#"{"access_token":"a"}"#, 0),
            Err(TokenError::Other(_))
        ));
    }

    /// The calls go to the service's endpoints, in the formats it reads.
    #[test]
    fn the_calls_are_what_the_service_reads() {
        let reg = register_call(BASE, LOOPBACK_FOR_TEST);
        assert_eq!(reg.url, "https://mcp.3dneweraai.com/oauth/register");
        let body: Value = serde_json::from_str(reg.body.as_deref().unwrap()).unwrap();
        assert_eq!(body["redirect_uris"][0], LOOPBACK_FOR_TEST);
        assert_eq!(body["token_endpoint_auth_method"], "none");
        let code = code_call(BASE, "cid", "c0de", "ver", "http://127.0.0.1:9/callback");
        assert_eq!(code.url, "https://mcp.3dneweraai.com/oauth/token");
        let form: std::collections::HashMap<String, String> =
            url::form_urlencoded::parse(code.body.as_deref().unwrap().as_bytes())
                .into_owned()
                .collect();
        assert_eq!(form["grant_type"], "authorization_code");
        assert_eq!(form["code_verifier"], "ver");
        assert_eq!(form["redirect_uri"], "http://127.0.0.1:9/callback");
        let get = get_call(format!("{BASE}/credits/v1"), "tok");
        assert!(!get.post);
        assert_eq!(
            get.headers,
            vec![("authorization", "Bearer tok".to_owned())]
        );
        assert!(!format!("{get:?}").contains("Bearer"), "{get:?}");
    }

    const LOOPBACK_FOR_TEST: &str = "http://127.0.0.1/callback";

    #[test]
    fn the_credits_answer_becomes_the_panel() {
        let body = r#"{
            "credits": 112, "plan": 0, "topup": 112,
            "statement": [
                {"at": "2026-12-06T10:00:00Z", "what": "grant", "bucket": "topup", "milli": 120000},
                {"at": "2026-12-07T09:30:00Z", "what": "ai", "bucket": "topup", "milli": -1250},
                {"at": "2026-12-07T09:45:00Z", "what": "render_photo", "bucket": "topup", "milli": -10000}
            ],
            "prices": {"version": "2026-12-07", "renders": [
                {"item": "photo", "quality": "good", "max_pixels": 960000, "credits": 10},
                {"item": "video_second", "quality": "draft", "max_pixels": 921600, "credits": 7}
            ]},
            "ai_enabled": true
        }"#;
        let c = read_credits(body).unwrap();
        assert_eq!((c.credits, c.plan, c.topup), (112, 0, 112));
        assert!(c.ai_enabled);
        assert_eq!(c.prices_version, "2026-12-07");
        let whats: Vec<&str> = c.statement.iter().map(|e| e.what.as_str()).collect();
        assert_eq!(whats, ["render_photo", "ai", "grant"], "newest first");
        assert_eq!(c.statement[1].milli, -1250);
        assert_eq!(c.renders.len(), 2);
        assert_eq!(c.renders[0].credits, 10);
        assert_eq!(c.renders[1].item, "video_second");
        assert!(c.free_photos.is_none(), "an older service says nothing");
        assert_eq!(c.buy.membership_url(), MEMBERSHIP_URL);
        assert_eq!(c.buy.packages().len(), 2);
        assert_eq!(c.photo_price(), Some(10));
        assert!(read_credits("{}").is_err(), "no balance, no panel");
        let empty = read_credits(r#"{"credits": 0}"#).unwrap();
        assert!(empty.statement.is_empty() && !empty.ai_enabled);
    }

    /// What to buy and where, and the free photos, as the service sends them.
    #[test]
    fn the_credits_answer_says_where_to_buy() {
        let body = r#"{
            "credits": 491, "plan": 0, "topup": 491, "statement": [],
            "ai_enabled": true,
            "free_photos": {"used": 3, "quota": 20},
            "buy": {
                "membership_url": "https://buymeacoffee.com/x/membership",
                "extras_url": "javascript:alert(1)",
                "link_code": "NE-AB12CD34",
                "memberships": [{"id": "pro-m", "period": "month", "usd": 15, "credits": 1500}],
                "packages": [{"id": "p1", "usd": 10, "credits": 1000}, {"id": "p2", "usd": 20, "credits": 2100}]
            }
        }"#;
        let c = read_credits(body).unwrap();
        assert_eq!(c.free_photos.map(FreePhotos::left), Some(17));
        assert_eq!(c.buy.link_code, "NE-AB12CD34");
        assert_eq!(
            c.buy.membership_url(),
            "https://buymeacoffee.com/x/membership"
        );
        assert_eq!(c.buy.extras_url(), EXTRAS_URL, "only https opens");
        assert_eq!(c.buy.memberships()[0].credits, 1500);
        assert_eq!(c.buy.packages()[1].credits, 2100);
        assert_eq!(usd_text(15.0, true), "15");
        assert_eq!(usd_text(9.9, true), "9,90");
        assert_eq!(thousands(2100, true), "2.100");
        assert_eq!(thousands(1000, false), "1,000");
        assert_eq!(thousands(42, false), "42");
    }

    #[test]
    fn statement_lines_have_friendly_names_and_signs() {
        assert_eq!(milli_text(120_000, true), "+120");
        assert_eq!(milli_text(-1_250, true), "−1,25");
        assert_eq!(milli_text(-1_250, false), "−1.25");
        assert_eq!(milli_text(-5, false), "−0.005");
        assert_eq!(milli_text(0, false), "+0");
        for what in [
            "ai",
            "grant",
            "purchase",
            "expire",
            "render_photo",
            "render_video",
        ] {
            assert_ne!(what_label(what), what, "{what} has a name");
        }
        assert_eq!(what_label("something_new"), "something_new");
        let balance = read_balance(
            r#"{"credits": 42, "milli": {"plan": 0, "topup": 42500}, "enabled": true}"#,
        )
        .unwrap();
        assert_eq!(
            balance,
            Balance {
                credits: 42,
                enabled: true
            }
        );
    }

    #[test]
    fn errors_on_credits_say_what_to_do() {
        let said =
            |status: u16, body: &str| newera_agent::anthropic::error_from(status, body).to_string();
        assert_eq!(
            trouble(&said(
                402,
                r#"{"type":"error","error":{"type":"insufficient_credits","message":"the balance does not cover this call"}}"#
            )),
            Some(Trouble::NoCredits)
        );
        assert_eq!(
            trouble(&said(
                401,
                r#"{"type":"error","error":{"type":"authentication_error","message":"sign in"}}"#
            )),
            Some(Trouble::SignIn)
        );
        assert_eq!(
            trouble(&said(
                503,
                r#"{"type":"error","error":{"type":"hosted_disabled","message":"not available"}}"#
            )),
            Some(Trouble::Off)
        );
        assert_eq!(
            trouble(&said(
                503,
                r#"{"type":"error","error":{"type":"hosted_cap","message":"limit for today"}}"#
            )),
            Some(Trouble::Cap)
        );
        assert_eq!(trouble("Busy: HTTP 529: overloaded"), None);
    }
}
