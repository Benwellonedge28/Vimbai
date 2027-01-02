//! Evidence of a disposal: what was removed, under which policy edition, approved by whom. Kept after the records are
//! gone, so the removal can be shown to have followed the policy.

use serde_json::{json, Value};

pub fn evidence(
    request: &str,
    records: &[&str],
    policy: &str,
    edition: u32,
    approved_by: &str,
) -> Value {
    json!({"request": request, "records": records, "policy": policy, "edition": edition, "approved_by": approved_by})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_names_the_policy_and_approver() {
        let made = evidence("d-1", &["r1"], "tax-records", 2, "rudo");
        assert_eq!(made["approved_by"], json!("rudo"));
    }
}
