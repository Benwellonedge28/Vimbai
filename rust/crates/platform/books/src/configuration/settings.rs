//! The money a Book keeps, and how exact it is.
//!
//! A Book may keep its books in any currency and raise documents in others. The decimal places come from here for all of them: first
//! from the register of the crate `vimbai_currency`, then, for money of the Book's own, from the currencies it keeps. An unknown currency is refused and
//! never taken for one with two places.

use serde_json::Value;
use vimbai_common::Money;
use vimbai_currency::registry::bundled;
use vimbai_currency::CurrencyError;

use vimbai_store::read::field;
use vimbai_store::{BookScope, Graph, Records, StoreError, CURRENCY, STANDARDS_CONFIG};

/// The money this Book keeps its books in. A Book that never said keeps dollars, as the first settings did; a Book that cannot be
/// read is an error, because its money is then not known.
pub fn book_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<String, StoreError> {
    let rows = Records::new(graph, STANDARDS_CONFIG).every_newest_first(scope)?;
    let stated = rows
        .iter()
        .map(|row| field(row, "reporting_currency").trim())
        .find(|code| !code.is_empty());
    Ok(stated.unwrap_or("USD").to_uppercase())
}

/// The decimal places of a currency, or a refusal that names it.
pub fn places(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
) -> Result<i64, StoreError> {
    // the register is asked first. Until 2026-12-27 a change of a currency's symbol set its places to none, and a Book may still
    // hold a dollar saved like that
    if let Ok(known) = standard_places(code) {
        return Ok(known);
    }
    let held = Records::new(graph, CURRENCY).every(scope)?;
    places_among(&held, code)
}

/// The same, with the Book's currencies already read.
pub fn places_among(held: &[Value], code: &str) -> Result<i64, StoreError> {
    let code = code.trim();
    if let Ok(known) = standard_places(code) {
        return Ok(known);
    }
    let own = held
        .iter()
        .find(|row| field(row, "code").eq_ignore_ascii_case(code))
        .and_then(|row| row.get("decimal_places"))
        .and_then(Value::as_i64);
    match own {
        Some(places) => Ok(places),
        None => standard_places(code),
    }
}

/// The places a currency has in the register, for work that has no Book.
pub fn standard_places(code: &str) -> Result<i64, StoreError> {
    bundled()
        .money(code)
        .and_then(vimbai_currency::definition::CurrencyDefinition::places)
        .map_err(|error| StoreError::BadRequest(in_words(&error)))
}

fn in_words(error: &CurrencyError) -> String {
    match error {
        CurrencyError::UnknownCurrency(code) => format!(
            "{code} is not a currency known here. Add it to this Book's currencies first, with its decimal places."
        ),
        other => format!("{other}."),
    }
}

/// Refuses an amount with a part smaller than the currency has: a yen has no cents.
pub fn payable(code: &str, places: i64, amount: &Money, what: &str) -> Result<(), StoreError> {
    if amount.round(places) == *amount {
        return Ok(());
    }
    let has = match places {
        0 => "no decimal places".to_owned(),
        1 => "one decimal place".to_owned(),
        more => format!("{more} decimal places"),
    };
    Err(StoreError::BadRequest(format!(
        "{what} is {}, but {code} has {has}, so it cannot be paid.",
        amount.to_every_place()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vimbai_store::fake::MemoryGraph;

    fn book() -> (MemoryGraph, BookScope) {
        (MemoryGraph::new(), BookScope::new("user-1", "book-1"))
    }

    #[test]
    fn a_books_own_money_has_its_own_places_and_an_unknown_one_is_refused() {
        let (graph, scope) = book();
        assert_eq!(places(&graph, &scope, "jpy").expect("yen"), 0);
        assert_eq!(places(&graph, &scope, "KWD").expect("dinars"), 3);
        let refused = places(&graph, &scope, "LETS").expect_err("nobody knows it");
        assert!(refused
            .to_string()
            .contains("LETS is not a currency known here"));
        Records::new(&graph, CURRENCY)
            .create(&scope, &json!({"code": "LETS", "decimal_places": 1}))
            .expect("an own currency");
        assert_eq!(places(&graph, &scope, "lets").expect("its places"), 1);

        // a dollar that a change of its symbol once saved with no places still has two
        let spoiled = json!({"code": "USD", "decimal_places": 0});
        assert_eq!(places_among(&[spoiled], "USD").expect("cents"), 2);
    }

    #[test]
    fn a_book_that_never_said_keeps_dollars() {
        let (graph, scope) = book();
        assert_eq!(book_currency(&graph, &scope).expect("a currency"), "USD");
        Records::new(&graph, STANDARDS_CONFIG)
            .create(&scope, &json!({"reporting_currency": " kwd "}))
            .expect("the settings");
        assert_eq!(book_currency(&graph, &scope).expect("a currency"), "KWD");
    }

    #[test]
    fn a_part_nobody_can_pay_is_refused_with_every_digit() {
        let amount = Money::parse("12345678901234567890.505").expect("an amount");
        assert!(payable("KWD", 3, &amount, "The total").is_ok());
        let why = payable("JPY", 0, &amount, "The total").expect_err("no such yen");
        assert!(why
            .to_string()
            .contains("The total is 12345678901234567890.505, but JPY has no decimal places"));
    }
}
