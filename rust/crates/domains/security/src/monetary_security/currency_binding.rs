//! Check currency identity against the currency captured by an authoritative caller.

use vimbai_currency::definition::CurrencyDefinition;
use vimbai_currency::registry::bundled;
use vimbai_store::{read::refused, StoreError};

/// Find the currency in the register and enforce its canonical spelling.
pub fn require_bound_currency(
    expected: &str,
    presented: &str,
) -> Result<&'static CurrencyDefinition, StoreError> {
    if expected.len() != 3 || !expected.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(refused("security.money.unknown_bound_currency"));
    }
    let currency = bundled()
        .money(expected)
        .map_err(|_| refused("security.money.unknown_bound_currency"))?;
    if presented != currency.code.as_str() {
        return Err(refused("security.money.currency_binding_mismatch"));
    }
    Ok(currency)
}

pub(super) fn reject_unsupported_selectors(value: &serde_json::Value) -> Result<(), StoreError> {
    const SELECTORS: &[&str] = &[
        "currency",
        "currency_code",
        "functional_currency",
        "transaction_currency",
        "exchange_rate",
        "exchange_rate_id",
        "rounding",
        "rounding_policy",
        "rounding_evidence",
    ];
    if SELECTORS.iter().any(|key| value.get(*key).is_some()) {
        return Err(refused(
            "security.journal.unsupported_currency_or_rounding_selector",
        ));
    }
    Ok(())
}
