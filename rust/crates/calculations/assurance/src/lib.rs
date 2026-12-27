//! Audit assurance assessments: evidence, going concern, governance and due diligence.
//!
//! Each module records what the Python service decided and why a choice might look odd, so a
//! reviewer can tell a deliberate simplification from a defect.

#![forbid(unsafe_code)]

pub mod due_diligence;
pub mod evidence;
pub mod going_concern;
pub mod governance;

use serde_json::Value;
use vimbai_common::money::amount_of;
use vimbai_common::Money;

/// The figure of that name. One that was not sent, or cannot be read, is refused by name.
fn figure(from: Option<&Value>, key: &str) -> Result<Money, String> {
    amount_of(from.and_then(|held| held.get(key))).map_err(|why| format!("{key}: {why}"))
}

/// The same for a figure that may be left out, and then there is none of it.
fn or_nothing(from: Option<&Value>, key: &str) -> Result<Money, String> {
    from.map_or(Ok(Money::zero()), |held| {
        vimbai_common::figures::or_nothing(held, key)
    })
}

/// So many hundredths.
fn hundredths(of: i64) -> Money {
    Money::from_i64(of).over(&Money::from_i64(100))
}

/// `audit-evidence-service /evaluate`.
pub fn audit_evidence_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    evidence::evaluate(payload)
}

/// `going-concern-service /assess`.
pub fn going_concern_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    going_concern::assess(payload)
}

/// `corporate-governance-service /assess`.
pub fn corporate_governance_from_json(
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    governance::assess(payload)
}

/// `due-diligence-service /assess`.
pub fn due_diligence_from_json(payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    due_diligence::assess(payload)
}
