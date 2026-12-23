//! What the service needs to know about where it runs, from the environment.

use anyhow::Context as _;

/// How sign-in links reach people.
#[derive(Clone)]
pub enum Mail {
    /// Through Resend's HTTP API.
    Resend { api_key: String, from: String },
    /// Into the log — for a machine that is only being tried out. Never in
    /// production: whoever reads the log could sign in as anyone.
    Log,
    /// Not set up yet: sign-in by email is off, and everything else — the
    /// relay above all — keeps working.
    Off,
}

/// Google as a way to sign in, when configured.
#[derive(Clone)]
pub struct Google {
    pub client_id: String,
    pub client_secret: String,
}

// Secrets stay out of logs and panics.
impl std::fmt::Debug for Mail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Resend { from, .. } => {
                write!(f, "Resend {{ from: {from:?}, api_key: <hidden> }}")
            }
            Self::Log => f.write_str("Log"),
            Self::Off => f.write_str("Off"),
        }
    }
}

impl std::fmt::Debug for Google {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Google {{ client_id: {:?}, client_secret: <hidden> }}",
            self.client_id
        )
    }
}

/// The assistant on the project's own credits (`/ai/v1/messages`). Off by
/// default: with `enabled` false, every call is answered "use your own key".
#[derive(Clone)]
pub struct Ai {
    /// `AI_HOSTED_ENABLED`, the switch that turns it off without a deploy
    /// (I6). On only with a key to forward with.
    pub enabled: bool,
    /// `AI_ANTHROPIC_API_KEY`: a key from a workspace of its own in the
    /// Anthropic Console, whose spending limit sits below the monthly cap
    /// (I4).
    pub anthropic_key: Option<String>,
    /// `AI_ANTHROPIC_BASE_URL`, the API itself unless a test points it away.
    pub anthropic_url: String,
    /// `ANTHROPIC_ADMIN_KEY`, read-only use: the Usage and Cost report the
    /// daily reconciliation compares against the ledger (I7).
    pub admin_key: Option<String>,
    /// `AI_ANTHROPIC_WORKSPACE_ID`: whose cost the reconciliation reads.
    pub workspace_id: Option<String>,
    /// `AI_DAILY_CAP_USD` and `AI_MONTHLY_CAP_USD`, in micro-dollars: what
    /// the provider may cost in a day and a month, every account together
    /// (I3).
    pub daily_cap_micro: u64,
    pub monthly_cap_micro: u64,
    /// `AI_MAX_TOKENS`: the largest `max_tokens` a call may ask for (I5).
    pub max_tokens: u32,
    /// `AI_CALLS_PER_MINUTE`, per account (I5).
    pub calls_per_minute: usize,
    /// `AI_MIN_MARGIN`: below this share of the month's net revenue left
    /// after the API, the reconciliation raises an alarm (I7).
    pub min_margin: f64,
    /// `AI_ALERT_EMAIL`: where the reconciliation's alarms go.
    pub alert_email: Option<String>,
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            enabled: false,
            anthropic_key: None,
            anthropic_url: newera_agent::anthropic::DEFAULT_BASE_URL.to_owned(),
            admin_key: None,
            workspace_id: None,
            daily_cap_micro: 5_000_000,
            monthly_cap_micro: 50_000_000,
            max_tokens: newera_agent::session::DEFAULT_MAX_TOKENS,
            calls_per_minute: 20,
            min_margin: 0.4,
            alert_email: None,
        }
    }
}

impl Ai {
    /// Whether calls go through: switched on, and with a key to send.
    pub fn on(&self) -> bool {
        self.enabled && self.anthropic_key.is_some()
    }

    fn from_env(var: &dyn Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let usd = |name: &str, default: u64| -> anyhow::Result<u64> {
            Ok(match var(name) {
                Some(v) => {
                    let dollars: f64 = v.trim().parse().with_context(|| name.to_owned())?;
                    anyhow::ensure!(dollars >= 0.0, "{name} is negative");
                    to_micro(dollars)
                }
                None => default,
            })
        };
        let defaults = Self::default();
        let ai = Self {
            enabled: var("AI_HOSTED_ENABLED").is_some_and(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                )
            }),
            anthropic_key: var("AI_ANTHROPIC_API_KEY"),
            anthropic_url: var("AI_ANTHROPIC_BASE_URL").map_or(defaults.anthropic_url, |u| {
                u.trim_end_matches('/').to_owned()
            }),
            admin_key: var("ANTHROPIC_ADMIN_KEY"),
            workspace_id: var("AI_ANTHROPIC_WORKSPACE_ID"),
            daily_cap_micro: usd("AI_DAILY_CAP_USD", defaults.daily_cap_micro)?,
            monthly_cap_micro: usd("AI_MONTHLY_CAP_USD", defaults.monthly_cap_micro)?,
            max_tokens: var("AI_MAX_TOKENS")
                .map(|v| v.trim().parse().context("AI_MAX_TOKENS"))
                .transpose()?
                .unwrap_or(defaults.max_tokens),
            calls_per_minute: var("AI_CALLS_PER_MINUTE")
                .map(|v| v.trim().parse().context("AI_CALLS_PER_MINUTE"))
                .transpose()?
                .unwrap_or(defaults.calls_per_minute),
            min_margin: var("AI_MIN_MARGIN")
                .map(|v| share(&v).context("AI_MIN_MARGIN"))
                .transpose()?
                .unwrap_or(defaults.min_margin),
            alert_email: var("AI_ALERT_EMAIL"),
        };
        if ai.enabled && ai.anthropic_key.is_none() {
            tracing::warn!(
                "AI_HOSTED_ENABLED without AI_ANTHROPIC_API_KEY: the hosted assistant stays off"
            );
        }
        Ok(ai)
    }
}

/// A share between 0 and 1, such as a margin. `NaN` would parse and then
/// compare false with everything, silencing the alarm it sets.
fn share(text: &str) -> anyhow::Result<f64> {
    let value: f64 = text.trim().parse()?;
    anyhow::ensure!(
        value.is_finite() && (0.0..=1.0).contains(&value),
        "{value} is not a share between 0 and 1"
    );
    Ok(value)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn to_micro(dollars: f64) -> u64 {
    (dollars * 1_000_000.0).round() as u64
}

impl std::fmt::Debug for Ai {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ai")
            .field("enabled", &self.enabled)
            .field(
                "anthropic_key",
                &self.anthropic_key.as_ref().map(|_| "<hidden>"),
            )
            .field("anthropic_url", &self.anthropic_url)
            .field("admin_key", &self.admin_key.as_ref().map(|_| "<hidden>"))
            .field("daily_cap_micro", &self.daily_cap_micro)
            .field("monthly_cap_micro", &self.monthly_cap_micro)
            .field("max_tokens", &self.max_tokens)
            .finish_non_exhaustive()
    }
}

#[derive(Clone)]
pub struct Config {
    /// Where this service is reached, without a trailing slash, e.g.
    /// `https://mcp.3dneweraai.com`. The issuer, and the base of every URL
    /// it hands out.
    pub public_url: String,
    pub database_url: String,
    /// Pages allowed to call the account endpoints with the person's cookie:
    /// the editor at 3dneweraai.com.
    pub site_origins: Vec<String>,
    pub mail: Mail,
    pub google: Option<Google>,
    /// The browser editor, where "open in the editor" goes.
    pub editor_url: String,
    /// The port to listen on, on every interface of the container; the
    /// Cloudflare tunnel in front is what reaches it.
    pub port: u16,
    /// The assistant on the project's credits.
    pub ai: Ai,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("public_url", &self.public_url)
            .field("database_url", &"<hidden>")
            .field("site_origins", &self.site_origins)
            .field("mail", &self.mail)
            .field("google", &self.google)
            .field("editor_url", &self.editor_url)
            .field("port", &self.port)
            .field("ai", &self.ai)
            .finish()
    }
}

impl Config {
    /// Reads the configuration.
    ///
    /// # Errors
    ///
    /// When a required variable is missing or malformed.
    pub fn from_env() -> anyhow::Result<Self> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        let public_url = var("NEWERA_PUBLIC_URL")
            .unwrap_or_else(|| "https://mcp.3dneweraai.com".to_owned())
            .trim_end_matches('/')
            .to_owned();
        let database_url = var("DATABASE_URL").context("DATABASE_URL is required")?;
        let site_origins = var("NEWERA_SITE_ORIGINS")
            .unwrap_or_else(|| "https://3dneweraai.com,https://www.3dneweraai.com".to_owned())
            .split(',')
            .map(|o| o.trim().trim_end_matches('/').to_owned())
            .filter(|o| !o.is_empty())
            .collect();
        let mail = match (var("RESEND_API_KEY"), var("NEWERA_MAIL")) {
            (Some(api_key), _) => Mail::Resend {
                api_key,
                from: var("NEWERA_MAIL_FROM")
                    .unwrap_or_else(|| "3D New Era AI <entrar@3dneweraai.com>".to_owned()),
            },
            (None, Some(mode)) if mode == "log" => Mail::Log,
            _ => {
                tracing::warn!(
                    "no RESEND_API_KEY: sign-in by email is off (NEWERA_MAIL=log prints links, for trying it out)"
                );
                Mail::Off
            }
        };
        let google = match (var("GOOGLE_CLIENT_ID"), var("GOOGLE_CLIENT_SECRET")) {
            (Some(client_id), Some(client_secret)) => Some(Google {
                client_id,
                client_secret,
            }),
            _ => None,
        };
        let editor_url =
            var("NEWERA_EDITOR_URL").unwrap_or_else(|| "https://3dneweraai.com/app/".to_owned());
        let port = var("PORT")
            .map(|p| p.parse().context("PORT"))
            .transpose()?
            .unwrap_or(7979);
        let ai = Ai::from_env(&var)?;
        Ok(Self {
            public_url,
            database_url,
            site_origins,
            mail,
            google,
            editor_url,
            port,
            ai,
        })
    }

    /// Cookies go over HTTPS only, unless this runs on a plain-HTTP address
    /// for local testing.
    pub fn secure_cookies(&self) -> bool {
        self.public_url.starts_with("https://")
    }
}

#[cfg(test)]
mod tests {
    use super::share;

    /// A margin that is not a share between 0 and 1 is refused at start, not
    /// left to silence the alarm it sets.
    #[test]
    fn a_margin_is_a_share() {
        assert!((share("0.4").unwrap() - 0.4).abs() < 1e-12);
        assert!((share(" 0 ").unwrap()).abs() < 1e-12);
        for bad in ["NaN", "inf", "-0.1", "1.5", "x"] {
            assert!(share(bad).is_err(), "{bad}");
        }
    }
}
