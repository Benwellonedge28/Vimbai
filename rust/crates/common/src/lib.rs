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
pub mod numbers;
pub mod numeric;
pub mod primitives;
pub mod temporal;
pub mod validation;

pub use ids::service_id;
pub use money::{Money, MoneyError};

/// Round a `f64` to `places` decimals using round-half-to-even on the
/// shortest decimal representation, matching Python's `round()`
/// behaviour closely enough for API-output parity.
pub fn py_round(value: f64, places: usize) -> f64 {
    // Rust's fixed-precision float formatting rounds ties-to-even on the
    // exact binary value, matching Python's round() semantics.
    format!("{:.*}", places, value).parse().unwrap_or(value)
}

/// Round to 2 decimal places (the dominant currency/report precision).
pub fn py_round2(value: f64) -> f64 {
    py_round(value, 2)
}

/// "Favorable"/"Adverse" classification used across variance services.
pub fn favorable_adverse(value: f64) -> &'static str {
    if value > 0.0 {
        "Favorable"
    } else {
        "Adverse"
    }
}

/// Python's `repr` for a float: shortest round-tripping form, with a trailing `.0` kept on whole
/// numbers. Rust's `Display` already gives the shortest form, so only the suffix is added.
pub fn py_float_repr(value: f64) -> String {
    let text = format!("{value}");
    if text.contains('.') || text.contains('e') || text.contains("inf") || text.contains("NaN") {
        text
    } else {
        format!("{text}.0")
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
    fn rounds_half_to_even_like_python() {
        assert_eq!(py_round2(2.675), 2.67); // python: round(2.675, 2) == 2.67
        assert_eq!(py_round2(1.005), 1.0); // python: round(1.005, 2) == 1.0
        assert_eq!(py_round2(2.5), 2.5);
        assert_eq!(py_round(0.125, 2), 0.12); // banker's rounding
    }

    #[test]
    fn classifies_favorable() {
        assert_eq!(favorable_adverse(5.0), "Favorable");
        assert_eq!(favorable_adverse(-0.01), "Adverse");
        assert_eq!(favorable_adverse(0.0), "Adverse");
    }
}
