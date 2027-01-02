//! Checking the ledger evidence a package carries: the journal records it holds run from the cut's start to its end in
//! sequence, with none missing. Whether the entries balance is the ledger's own check, not this one's.

use serde_json::Value;

use super::Check;

pub fn check(rows: &[Value], through_sequence: i64) -> Check {
    let mut sequences: Vec<i64> = rows
        .iter()
        .filter_map(|row| row.get("sequence").and_then(Value::as_i64))
        .collect();
    sequences.sort_unstable();
    let gapless = sequences
        .iter()
        .enumerate()
        .all(|(index, seq)| i64::try_from(index).map(|at| at + 1) == Ok(*seq));
    if gapless && sequences.last().copied().unwrap_or(0) == through_sequence {
        Check {
            name: "ledger_evidence",
            passed: true,
            detail: String::new(),
        }
    } else {
        Check {
            name: "ledger_evidence",
            passed: false,
            detail: format!("The journal does not run 1 to {through_sequence} without gaps."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_missing_journal_entry_fails() {
        let rows = [json!({"sequence": 1}), json!({"sequence": 2})];
        assert!(check(&rows, 2).passed);
        assert!(!check(&[json!({"sequence": 1}), json!({"sequence": 3})], 3).passed);
    }
}
