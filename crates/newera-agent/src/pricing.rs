//! What each call costs, by the dated price table (invariant I9).
//!
//! Prices live in `prices.json`, with the date they were checked. A call's
//! cost comes out in whole micro-dollars (decision A11): adding up thousands
//! of calls accumulates no rounding, and the same number serves the hosted
//! service's ledger. A model missing from the table has no known cost, so it
//! does not run: [`Prices::check`] refuses before the first call.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Usage;

/// The table built into the binary, as it is in the repository.
const TABLE: &str = include_str!("../prices.json");

/// Micro-dollars per million tokens, for each kind of token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

/// A model's price: the normal rates and, when there are any, the long-context
/// ones (Haiku 5.5 charges other rates once the prompt passes 100 thousand
/// tokens).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelPrice {
    pub base: Rates,
    /// From how many prompt tokens `long` applies.
    pub long_above: Option<u64>,
    pub long: Option<Rates>,
}

impl ModelPrice {
    /// The rates that apply to a call with this usage.
    pub fn rates_for(&self, usage: &Usage) -> Rates {
        match (self.long_above, self.long) {
            (Some(above), Some(long)) if usage.prompt() > above => long,
            _ => self.base,
        }
    }

    /// The call's cost in micro-dollars, rounded up: the bill never comes out
    /// lower than the provider's.
    pub fn cost_micro(&self, usage: &Usage) -> u64 {
        let r = self.rates_for(usage);
        let total = u128::from(usage.input) * u128::from(r.input)
            + u128::from(usage.cache_read) * u128::from(r.cache_read)
            + u128::from(usage.cache_write) * u128::from(r.cache_write)
            + u128::from(usage.output) * u128::from(r.output);
        u64::try_from(total.div_ceil(1_000_000)).unwrap_or(u64::MAX)
    }

    /// A call's worst case, what is reserved before calling (I1): every
    /// `prompt` token at the dearest input rate the model has (writing to the
    /// cache costs more than plain input, and Haiku's long context more still)
    /// and `max_tokens` of output at the dearest output rate. No mix of input,
    /// cache and output that fits in those costs more.
    pub fn worst_case_micro(&self, prompt: u64, max_tokens: u32) -> u64 {
        let tables = [Some(self.base), self.long];
        let input = tables
            .iter()
            .flatten()
            .map(|r| r.input.max(r.cache_write))
            .max()
            .unwrap_or(0);
        let output = tables.iter().flatten().map(|r| r.output).max().unwrap_or(0);
        let total =
            u128::from(prompt) * u128::from(input) + u128::from(max_tokens) * u128::from(output);
        u64::try_from(total.div_ceil(1_000_000)).unwrap_or(u64::MAX)
    }
}

/// The whole table, with the date the prices were checked.
#[derive(Debug, Clone)]
pub struct Prices {
    pub checked: String,
    pub source: String,
    models: BTreeMap<String, ModelPrice>,
}

#[derive(Deserialize)]
struct RawRates {
    input: f64,
    output: f64,
    cache_read: f64,
    cache_write: f64,
}

#[derive(Deserialize)]
struct RawLong {
    above: u64,
    #[serde(flatten)]
    rates: RawRates,
}

#[derive(Deserialize)]
struct RawModel {
    #[serde(flatten)]
    rates: RawRates,
    long_context: Option<RawLong>,
}

#[derive(Deserialize)]
struct RawTable {
    checked: String,
    source: String,
    models: BTreeMap<String, RawModel>,
}

/// Dollars per million become micro-dollars per million, with no decimals.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn micro(usd: f64) -> u64 {
    (usd * 1_000_000.0).round().max(0.0) as u64
}

impl From<&RawRates> for Rates {
    fn from(r: &RawRates) -> Self {
        Self {
            input: micro(r.input),
            output: micro(r.output),
            cache_read: micro(r.cache_read),
            cache_write: micro(r.cache_write),
        }
    }
}

impl Prices {
    /// The repository's table.
    ///
    /// # Panics
    ///
    /// Only if `prices.json` is malformed, which the tests do not let through.
    pub fn embedded() -> Self {
        Self::parse(TABLE).expect("prices.json is checked by the tests")
    }

    /// Reads a table in the format of `prices.json`.
    pub fn parse(json: &str) -> Result<Self, String> {
        let raw: RawTable = serde_json::from_str(json).map_err(|e| format!("prices: {e}"))?;
        let models = raw
            .models
            .iter()
            .map(|(name, m)| {
                (
                    name.clone(),
                    ModelPrice {
                        base: Rates::from(&m.rates),
                        long_above: m.long_context.as_ref().map(|l| l.above),
                        long: m.long_context.as_ref().map(|l| Rates::from(&l.rates)),
                    },
                )
            })
            .collect();
        Ok(Self {
            checked: raw.checked,
            source: raw.source,
            models,
        })
    }

    pub fn get(&self, model: &str) -> Option<&ModelPrice> {
        self.models.get(model)
    }

    /// The model's price, or why it cannot run.
    pub fn check(&self, model: &str) -> Result<&ModelPrice, String> {
        self.get(model).ok_or_else(|| {
            format!(
                "{model} is not in the price table (prices.json, checked on {}); \
                 without a price there is no way to estimate the cost. Priced models: {}",
                self.checked,
                self.models().collect::<Vec<_>>().join(", ")
            )
        })
    }

    pub fn models(&self) -> impl Iterator<Item = &str> {
        self.models.keys().map(String::as_str)
    }
}

/// Micro-dollars in dollars, for display.
#[allow(clippy::cast_precision_loss)]
pub fn usd(micro: u64) -> f64 {
    micro as f64 / 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The repository's table reads, has a date and only positive prices.
    #[test]
    fn the_table_reads() {
        let prices = Prices::embedded();
        assert_eq!(
            prices.checked.len(),
            10,
            "date YYYY-MM-DD: {}",
            prices.checked
        );
        for model in prices.models() {
            let p = prices.get(model).unwrap();
            assert!(p.base.input > 0 && p.base.output > p.base.input, "{model}");
            assert!(
                p.base.cache_read < p.base.input,
                "{model}: a cache read is cheaper"
            );
            assert!(
                p.base.cache_write > p.base.input,
                "{model}: writing to the cache costs more"
            );
        }
    }

    /// I9: every model the agent can use has a price. Adding a model to
    /// `MODELS` without its price in the table makes this test fail.
    #[test]
    fn every_model_the_agent_uses_has_a_price() {
        let prices = Prices::embedded();
        for model in crate::MODELS {
            assert!(
                prices.check(model).is_ok(),
                "{model} has no price in prices.json"
            );
        }
    }

    /// The prices of 2026-12-05: Sonnet 5.5 at US$ 2/10, cache reads at US$ 0.10.
    #[test]
    fn sonnet_costs_what_the_price_page_says() {
        let p = *Prices::embedded().get("claude-sonnet-5-5").unwrap();
        let usage = Usage {
            input: 1_000_000,
            cache_read: 1_000_000,
            cache_write: 1_000_000,
            output: 1_000_000,
        };
        assert_eq!(
            p.cost_micro(&usage),
            2_000_000 + 100_000 + 2_500_000 + 10_000_000
        );
    }

    /// Haiku 5.5 switches rates once the prompt passes 100 thousand tokens.
    #[test]
    fn haiku_charges_more_for_a_long_prompt() {
        let p = *Prices::embedded().get("claude-haiku-5-5").unwrap();
        let short = Usage {
            input: 100_000,
            ..Usage::default()
        };
        let long = Usage {
            input: 100_001,
            ..Usage::default()
        };
        assert_eq!(p.cost_micro(&short), 10_000);
        assert_eq!(p.cost_micro(&long), 50_001);
    }

    /// Fractions of a micro-dollar round up: nothing is ever charged short.
    #[test]
    fn fractions_round_up() {
        let p = *Prices::embedded().get("claude-haiku-5-5").unwrap();
        let one = Usage {
            cache_read: 1,
            ..Usage::default()
        };
        assert_eq!(p.cost_micro(&one), 1);
        assert_eq!(p.cost_micro(&Usage::default()), 0);
    }

    /// The worst case covers every mix of input, cache and output that fits in
    /// the prompt and `max_tokens`, writing all of it to the cache included.
    #[test]
    fn the_worst_case_covers_every_way_the_call_can_go() {
        let prices = Prices::embedded();
        for model in prices.models().collect::<Vec<_>>() {
            let p = *prices.get(model).unwrap();
            let (prompt, max) = (150_000u64, 16_000u32);
            let worst = p.worst_case_micro(prompt, max);
            for (input, cache_read, cache_write) in [
                (prompt, 0, 0),
                (0, prompt, 0),
                (0, 0, prompt),
                (prompt / 3, prompt / 3, prompt / 3),
            ] {
                let usage = Usage {
                    input,
                    cache_read,
                    cache_write,
                    output: u64::from(max),
                };
                assert!(p.cost_micro(&usage) <= worst, "{model}: {usage:?}");
            }
        }
    }

    #[test]
    fn an_unknown_model_is_refused_with_the_known_ones() {
        let why = Prices::embedded().check("claude-imaginary-9").unwrap_err();
        assert!(why.contains("claude-sonnet-5-5"), "{why}");
    }
}
