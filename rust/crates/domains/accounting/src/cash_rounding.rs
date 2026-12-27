//! A total that was rounded because it was paid in cash.
//!
//! Canada has no one-cent coin, so a debt of 12.34 is paid with 12.35. The debt is cleared at 12.34, the cash box gets 12.35, and the
//! cent goes to the account for rounding differences. This happens only when the caller says what cash changed hands; nothing is rounded
//! by itself.

use serde_json::Value;

use vimbai_books::configuration::settings::book_currency;
use vimbai_common::Money;
use vimbai_currency::jurisdiction::JurisdictionReference;
use vimbai_currency::registry::bundled;
use vimbai_store::read::{money, refused, text};
use vimbai_store::{BookScope, Graph, StoreError};

use crate::subsidiary_journals::account_for_purpose;

/// The cash that changed hands, and the account that takes the difference.
pub(crate) struct RoundedCash {
    pub cash: Money,
    pub account: String,
}

/// Reads `column`. `None` when the request does not name it, or names the amount itself.
///
/// The cash has to be the amount rounded to a step some country has on record for the Book's money. `country` narrows it to one. When
/// the amount lies halfway, either side will do, because countries differ in it.
pub(crate) fn rounded_cash(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    column: &str,
    amount: &Money,
) -> Result<Option<RoundedCash>, StoreError> {
    if payload.get(column).is_none_or(Value::is_null) {
        return Ok(None);
    }
    let cash = money(payload, column)?;
    if cash == *amount {
        return Ok(None);
    }
    if text(payload, "payment_method") != "cash" {
        return Err(refused(&format!(
            "{column} differs from the amount. Only a payment with payment_method cash is rounded."
        )));
    }
    if !text(payload, "document_currency").trim().is_empty() {
        return Err(refused(&format!(
            "{column} cannot be used for a document in another currency."
        )));
    }
    let code = book_currency(graph, scope)?;
    let country = match text(payload, "country").trim() {
        "" => None,
        named => Some(
            JurisdictionReference::read(named)
                .map_err(|_| refused("country has to be two letters, such as CA"))?,
        ),
    };
    let day = vimbai_common::temporal::read_date(&text(payload, "entry_date"))
        .map_err(|_| refused("entry_date is not a date"))?;
    let kept = bundled().money(&code).ok();
    let fits = bundled().cash_increments().iter().any(|one| {
        kept.is_some_and(|kept| *kept.currency() == one.currency)
            && country.is_none_or(|country| country == one.place)
            && one.period.includes(day)
            && is_rounded_to(&cash, amount, &one.step)
    });
    if !fits {
        return Err(refused(&format!(
            "{} is not {} rounded to a step cash is paid in for {code}. Leave {column} out, or send the cash that was paid.",
            cash.to_every_place(),
            amount.to_every_place()
        )));
    }
    let account = account_for_purpose(
        graph,
        scope,
        &text(payload, "rounding_account"),
        "rounding_difference",
        "expense",
    )?;
    Ok(Some(RoundedCash { cash, account }))
}

/// Whether `cash` is a multiple of `step`, more than nothing, and no more than half a step from `amount`.
fn is_rounded_to(cash: &Money, amount: &Money, step: &Money) -> bool {
    let two = Money::from_i64(2);
    let apart = cash.minus(amount).abs().times(&two);
    let steps = cash.over(step).round(0);
    !cash.is_zero() && !cash.is_negative() && steps.times(step) == *cash && apart <= *step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cash_is_the_nearest_step_and_never_nothing() {
        let money = |text: &str| Money::parse(text).expect("an amount");
        let fits = |cash: &str, amount: &str, step: &str| {
            is_rounded_to(&money(cash), &money(amount), &money(step))
        };
        assert!(fits("12.35", "12.34", "0.05") && fits("12.30", "12.32", "0.05"));
        assert!(!fits("12.30", "12.34", "0.05"), "the other step is nearer");
        assert!(!fits("12.36", "12.34", "0.05"), "no coin gives that");
        // halfway, both sides will do
        assert!(fits("5.10", "5.05", "0.10") && fits("5.00", "5.05", "0.10"));
        assert!(!fits("0", "0.02", "0.05"));
        let long = "98765432109876543210987654321.05";
        assert!(fits(long, "98765432109876543210987654321.03", "0.05"));
    }
}
