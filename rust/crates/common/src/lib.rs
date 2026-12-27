#![forbid(unsafe_code)]
//! Shared helpers for all Vimbai calculation libraries.

pub mod accumulation;
pub mod clock;
pub mod compatibility;
pub mod cryptography;
pub mod currencies;
pub mod dates;
pub mod document_money;
pub mod encoding;
pub mod errors;
pub mod figures;
pub mod foundation;
pub mod fx;
pub mod hash;
pub mod ids;
pub mod iso_currencies;
pub mod ledger;
pub mod monetary;
pub mod money;
pub mod normal;
pub mod numeric;
pub mod primitives;
pub mod temporal;
pub mod validation;

pub use ids::service_id;
pub use money::{Money, MoneyError};

/// Whether a difference worked out so that more is better, is in favour. No difference is not.
pub fn favorable_adverse(difference: &Money) -> &'static str {
    if *difference > Money::zero() {
        "Favorable"
    } else {
        "Adverse"
    }
}

/// Stamp an id onto a JSON answer. One definition for the whole workspace: the
/// advisory crate and the ledger kernel each carried a byte-identical copy.
pub fn with_id(mut answer: serde_json::Value, id: &str) -> serde_json::Value {
    if let serde_json::Value::Object(ref mut map) = answer {
        map.insert("id".to_string(), serde_json::Value::String(id.to_string()));
    }
    answer
}

/// The token signing secret a deployment supplies, if it supplies one.
///
/// Two components issue and verify the same tokens: the engine signs a caller in, the sync server refuses or accepts the result.
/// Each resolved the secret by its own rule - the engine from `VIMBAI_JWT_SECRET` then `JWT_SECRET`, the sync server from a file
/// beside its data and otherwise from a freshly generated value - so a deployment that set the variable had a sync server signing
/// with a secret no other component knew, and every token minted on one side was refused on the other. One rule, in the crate both
/// of them already depend on.
pub fn secret_from_environment() -> Option<String> {
    secret_from(|name| std::env::var(name).ok())
}

/// The same rule with the lookup supplied, so it can be read without touching process state.
pub fn secret_from(lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    for name in ["VIMBAI_JWT_SECRET", "JWT_SECRET"] {
        if let Some(value) = lookup(name) {
            let trimmed = value.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_favorable() {
        assert_eq!(favorable_adverse(&Money::from_i64(5)), "Favorable");
        assert_eq!(
            favorable_adverse(&Money::parse("-0.01").expect("an amount")),
            "Adverse"
        );
        assert_eq!(favorable_adverse(&Money::zero()), "Adverse");
    }
}
