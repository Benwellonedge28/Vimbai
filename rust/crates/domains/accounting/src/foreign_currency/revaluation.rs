//! Revaluation of open foreign currency balances: each revaluation is identified by its cutoff, source balance and rate
//! revision, and a committed outcome is recovered before any second attempt.

pub mod accounting_treatment;
pub mod calculation;
pub mod unrealised;

use std::collections::BTreeMap;

pub fn identity(cutoff: &str, balance_revision: u32, rate_revision: u32) -> String {
    format!("reval:{cutoff}:b{balance_revision}:r{rate_revision}")
}

pub fn attempt(committed: &BTreeMap<String, String>, id: &str) -> Result<(), String> {
    match committed.get(id) {
        Some(receipt) => Err(format!(
            "This revaluation was already committed as {receipt}."
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_committed_revaluation_is_recovered_not_redone() {
        let id = identity("2027-01-31", 4, 2);
        let committed = BTreeMap::from([(id.clone(), "J7".to_string())]);
        assert!(attempt(&committed, &id).is_err());
        assert!(attempt(&committed, &identity("2027-01-31", 4, 3)).is_ok());
    }
}
