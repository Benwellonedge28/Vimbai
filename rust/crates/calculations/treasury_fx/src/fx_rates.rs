//! Currencies and their rates: converting an amount, comparing the way through the dollar, writing an amount down, and a
//! transaction in more than one currency.

use serde::{Deserialize, Serialize};
use vimbai_common::money::every_place;
use vimbai_common::Money;

/// One currency.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Currency {
    pub code: String,
    pub name: String,
    pub symbol: String,
    pub decimal_places: u32,
    pub is_active: bool,
}

/// One unit of the first currency is worth `rate` of the second, from that day on.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExchangeRate {
    pub from_currency: String,
    pub to_currency: String,
    pub rate: Money,
    /// `YYYY-MM-DD`.
    pub effective_date: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrencyError {
    /// There is no rate for the two, nor one the other way round, nor two through the dollar.
    NoRate { from: String, to: String },
    /// The base currency of a transaction is not in the list.
    UnsupportedBase { code: String },
    /// The list does not say how many decimal places it has, and the register does not know it.
    UnknownPlaces { code: String },
    /// A rate that is zero or below.
    BadRate { from: String, to: String },
}

impl std::fmt::Display for CurrencyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CurrencyError::NoRate { from, to } => {
                write!(f, "No exchange rate found for {from} to {to}")
            }
            CurrencyError::UnsupportedBase { code } => {
                write!(f, "Base currency {code} not supported")
            }
            CurrencyError::UnknownPlaces { code } => {
                write!(
                    f,
                    "{code} is not a currency known here: put it in the list of currencies with its decimal places"
                )
            }
            CurrencyError::BadRate { from, to } => {
                write!(f, "the exchange rate for {from} to {to} must be above zero")
            }
        }
    }
}

impl std::error::Error for CurrencyError {}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Conversion {
    pub from_currency: String,
    pub to_currency: String,
    #[serde(serialize_with = "every_place")]
    pub original_amount: Money,
    #[serde(serialize_with = "every_place")]
    pub converted_amount: Money,
    pub rate_used: Money,
    /// The day that was asked for.
    pub rate_date: String,
    pub rounding_mode: String,
}

/// A rate as two amounts, `worth` for every `of`, so that nothing is rounded before the end.
#[derive(Debug, Clone, PartialEq)]
struct Rate {
    worth: Money,
    of: Money,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RateBook {
    pub rates: Vec<ExchangeRate>,
    pub currencies: Vec<Currency>,
}

impl RateBook {
    pub fn new(rates: Vec<ExchangeRate>, currencies: Vec<Currency>) -> Self {
        Self { rates, currencies }
    }

    /// The newest rate that was there on that day; the newest of all when no day was asked for. Of two on the same day the
    /// last one counts.
    fn lookup(&self, from: &str, to: &str, on: &str) -> Result<Option<Money>, CurrencyError> {
        let found = self
            .rates
            .iter()
            .filter(|rate| rate.from_currency == from && rate.to_currency == to)
            .filter(|rate| on.is_empty() || rate.effective_date.as_str() <= on)
            .max_by(|a, b| a.effective_date.cmp(&b.effective_date));
        match found {
            Some(rate) if rate.rate <= Money::zero() => Err(CurrencyError::BadRate {
                from: from.to_string(),
                to: to.to_string(),
            }),
            found => Ok(found.map(|rate| rate.rate.clone())),
        }
    }

    fn beside(&self, from: &str, to: &str, on: &str) -> Result<Option<Rate>, CurrencyError> {
        let one = Money::from_i64(1);
        if from == to {
            return Ok(Some(Rate {
                worth: one.clone(),
                of: one,
            }));
        }
        if let Some(worth) = self.lookup(from, to, on)? {
            return Ok(Some(Rate { worth, of: one }));
        }
        let turned = self.lookup(to, from, on)?;
        Ok(turned.map(|of| Rate { worth: one, of }))
    }

    /// The rate between the two, the opposite one turned round, or both through the dollar.
    fn rate(&self, from: &str, to: &str, on: &str) -> Result<Rate, CurrencyError> {
        if let Some(rate) = self.beside(from, to, on)? {
            return Ok(rate);
        }
        match (self.beside(from, "USD", on)?, self.beside("USD", to, on)?) {
            (Some(first), Some(second)) => Ok(Rate {
                worth: first.worth.times(&second.worth),
                of: first.of.times(&second.of),
            }),
            _ => Err(CurrencyError::NoRate {
                from: from.to_string(),
                to: to.to_string(),
            }),
        }
    }

    /// What one unit of the first currency was worth in the second on that day. An empty day asks for the newest rate.
    pub fn get_rate(&self, from: &str, to: &str, on: &str) -> Result<Money, CurrencyError> {
        let rate = self.rate(from, to, on)?;
        Ok(rate.worth.over(&rate.of))
    }

    fn currency(&self, code: &str) -> Option<&Currency> {
        self.currencies
            .iter()
            .find(|currency| currency.code == code)
    }

    /// From the list, then from the register of currencies. Until 2026-12-27 a currency in neither was taken to have two.
    fn decimal_places(&self, code: &str) -> Result<i64, CurrencyError> {
        if let Some(currency) = self.currency(code) {
            return Ok(i64::from(currency.decimal_places));
        }
        vimbai_currency::registry::bundled()
            .money(code)
            .and_then(vimbai_currency::definition::CurrencyDefinition::places)
            .map_err(|_| CurrencyError::UnknownPlaces {
                code: code.to_string(),
            })
    }

    /// `/convert`: at the rate of that day, rounded once, to the places of the second currency.
    ///
    /// Until 2026-12-26 the day was written in the answer and not looked at: the last rate in the list was used.
    pub fn convert(
        &self,
        from: &str,
        to: &str,
        amount: &Money,
        on: &str,
    ) -> Result<Conversion, CurrencyError> {
        let rate = self.rate(from, to, on)?;
        let converted = amount.times(&rate.worth).over(&rate.of);
        Ok(Conversion {
            from_currency: from.to_string(),
            to_currency: to.to_string(),
            original_amount: amount.clone(),
            converted_amount: converted.round_half_up(self.decimal_places(to)?),
            rate_used: rate.worth.over(&rate.of),
            rate_date: on.to_string(),
            rounding_mode: "HALF_UP".to_string(),
        })
    }

    /// `/format`: with its symbol, its decimal places and a comma after every thousand. An unknown currency shows every place.
    pub fn format_amount(&self, code: &str, amount: &Money) -> String {
        let written = match self.decimal_places(code) {
            Ok(places) => amount.abs().round_half_up(places).to_fixed(places),
            Err(_) => amount.abs().to_every_place(),
        };
        let (whole, rest) = match written.find('.') {
            Some(point) => written.split_at(point),
            None => (written.as_str(), ""),
        };
        let mut grouped = String::new();
        for (place, digit) in whole.chars().enumerate() {
            if place > 0 && (whole.len() - place) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        let symbol = self.currency(code).map_or("", |currency| &currency.symbol);
        let sign = if amount.is_negative() { "-" } else { "" };
        format!("{symbol}{sign}{grouped}{rest}")
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Triangulation {
    pub direct_conversion: Conversion,
    pub cross_conversion: Option<Conversion>,
    /// How much more, or less, the way through the dollar gives.
    pub difference: Option<Money>,
    /// The same in hundredths of what the direct way gives.
    pub potential_savings_percent: Option<Money>,
    pub recommendation: String,
}

/// `/triangulate`: is it better to change into dollars first? Yes when that gives over a tenth of a percent more. The
/// dollars in between are rounded, because that is what the bank pays out.
///
/// Until 2026-12-26 the advice was the wrong way round: it sent people through the dollar when that gave them less.
pub fn triangulate(
    book: &RateBook,
    from: &str,
    to: &str,
    amount: &Money,
) -> Result<Triangulation, CurrencyError> {
    let direct = book.convert(from, to, amount, "")?;
    if from == "USD" || to == "USD" {
        return Ok(Triangulation {
            direct_conversion: direct,
            recommendation: "No triangulation needed (same base currency)".to_string(),
            ..Default::default()
        });
    }
    let dollars = book.convert(from, "USD", amount, "")?;
    let cross = book.convert("USD", to, &dollars.converted_amount, "")?;
    let more = cross.converted_amount.minus(&direct.converted_amount);
    let saved = crate::percent(&more, &direct.converted_amount.abs());
    let tenth = Money::from_i64(1).over(&Money::from_i64(10));
    let better = saved.as_ref().is_some_and(|saved| *saved > tenth);
    Ok(Triangulation {
        direct_conversion: direct,
        cross_conversion: Some(cross),
        difference: Some(more),
        potential_savings_percent: saved.map(|saved| saved.round(4)),
        recommendation: if better {
            "Use cross-rate"
        } else {
            "Use direct rate"
        }
        .to_string(),
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TransactionLine {
    /// The base currency when it is empty.
    pub currency: String,
    pub amount: Money,
    pub account: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ConvertedLine {
    pub original_currency: String,
    #[serde(serialize_with = "every_place")]
    pub original_amount: Money,
    #[serde(serialize_with = "every_place")]
    pub converted_amount: Money,
    pub converted_to: String,
    pub account: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ValidatedTransaction {
    pub valid: bool,
    pub base_currency: String,
    #[serde(serialize_with = "every_place")]
    pub total_in_base: Money,
    pub line_count: usize,
    pub lines: Vec<ConvertedLine>,
}

/// `/validate-transaction`: every line in the base currency, rounded to its places, and then added up. The base currency has
/// to be in the list.
pub fn validate_multi_currency_transaction(
    book: &RateBook,
    base_currency: &str,
    lines: &[TransactionLine],
) -> Result<ValidatedTransaction, CurrencyError> {
    let base = base_currency.to_uppercase();
    if book.currency(&base).is_none() {
        return Err(CurrencyError::UnsupportedBase { code: base });
    }
    let mut converted = Vec::new();
    for line in lines {
        let currency = if line.currency.is_empty() {
            base.clone()
        } else {
            line.currency.to_uppercase()
        };
        let amount = if currency == base {
            line.amount.clone()
        } else {
            book.convert(&currency, &base, &line.amount, "")?
                .converted_amount
        };
        converted.push(ConvertedLine {
            original_currency: currency,
            original_amount: line.amount.clone(),
            converted_amount: amount,
            converted_to: base.clone(),
            account: line.account.clone(),
            description: line.description.clone(),
        });
    }
    Ok(ValidatedTransaction {
        valid: true,
        total_in_base: Money::sum(converted.iter().map(|line| &line.converted_amount)),
        base_currency: base,
        line_count: lines.len(),
        lines: converted,
    })
}
