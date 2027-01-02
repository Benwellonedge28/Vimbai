//! Offline accounting (OFFLINE-ACCOUNTING): a device evaluates facts within the scope it was authorised for while it
//! was connected, marks evidence that may be stale, and keeps every result provisional until the ledger's receipt
//! arrives.

use super::finality::{finality, Evidence, Finality};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provisional {
    pub operation: String,
    pub stale_evidence: Vec<String>,
    pub finality: Finality,
}

/// Evaluate offline: refuse anything outside the scopes the device holds, and note evidence older than its last sync.
pub fn evaluate(
    operation: &str,
    scope: &str,
    held_scopes: &[&str],
    evidence: &[(&str, &str)],
    last_sync: &str,
) -> Result<Provisional, String> {
    if !held_scopes
        .iter()
        .any(|held| scope == *held || scope.starts_with(&format!("{held}/")))
    {
        return Err(format!("This device was not given {scope} to work in."));
    }
    let stale = evidence
        .iter()
        .filter(|(_, seen)| *seen < last_sync)
        .map(|(name, _)| (*name).to_owned())
        .collect();
    Ok(Provisional {
        operation: operation.to_owned(),
        stale_evidence: stale,
        finality: finality(&Evidence::default()),
    })
}

pub fn settle(provisional: &mut Provisional, receipt: Option<&str>) {
    provisional.finality = finality(&Evidence {
        sync_acknowledged: true,
        ledger_receipt: receipt.map(str::to_owned),
        certification: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_offline_result_stays_provisional_without_a_receipt() {
        let mut result = evaluate(
            "op-1",
            "book-b/till",
            &["book-b"],
            &[("price-list", "2026-12-01"), ("stock", "2027-01-02")],
            "2027-01-01",
        )
        .unwrap();
        assert_eq!(result.stale_evidence, vec!["price-list".to_string()]);
        assert_eq!(result.finality, Finality::Proposed);
        settle(&mut result, None);
        assert_eq!(result.finality, Finality::Synchronised);
        settle(&mut result, Some("r-1"));
        assert_eq!(result.finality, Finality::Committed);
        assert!(evaluate("op-2", "book-c", &["book-b"], &[], "2027-01-01").is_err());
    }
}
