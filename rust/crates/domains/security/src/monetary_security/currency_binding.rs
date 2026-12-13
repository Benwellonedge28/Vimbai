//! Check currency identity against the currency captured by an authoritative caller.

use vimbai_common::iso_currencies::{find, IsoCurrency};
use vimbai_store::{read::refused, StoreError};

/// Resolve the existing shared currency entry and enforce its canonical spelling.
pub fn require_bound_currency(
    expected: &str,
    presented: &str,
) -> Result<&'static IsoCurrency, StoreError> {
    if expected.len() != 3 || !expected.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(refused("security.money.unknown_bound_currency"));
    }
    let currency =
        find(expected).ok_or_else(|| refused("security.money.unknown_bound_currency"))?;
    if presented != currency.code {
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
