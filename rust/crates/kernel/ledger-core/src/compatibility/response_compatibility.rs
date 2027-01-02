//! Old callers keep getting the answers they understand: the same codes for the same refusals. Where the old shape has no place for
//! "unknown" or "not all evidence seen", the answer says so in its own field rather than pretending to be sure.

use serde_json::{json, Value};

use crate::foundation::errors::LedgerError;

pub fn old_shape(
    result: Result<(), &LedgerError>,
    evidence_complete: bool,
    outcome_known: bool,
) -> Value {
    let mut out = match result {
        Ok(()) => json!({ "valid": true }),
        Err(why) => json!({ "valid": false, "code": why.code() }),
    };
    if !evidence_complete {
        out["evidence"] = json!("incomplete");
    }
    if !outcome_known {
        out["outcome"] = json!("unknown");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_codes_stay_and_uncertainty_is_labelled() {
        let refused = old_shape(
            Err(&LedgerError::Unbalanced {
                currency: "USD".into(),
            }),
            true,
            true,
        );
        assert_eq!(refused["code"], "ledger.unbalanced");
        let unsure = old_shape(Ok(()), false, false);
        assert_eq!(
            (unsure["evidence"].as_str(), unsure["outcome"].as_str()),
            (Some("incomplete"), Some("unknown"))
        );
        assert!(old_shape(Ok(()), true, true).get("outcome").is_none());
    }
}
