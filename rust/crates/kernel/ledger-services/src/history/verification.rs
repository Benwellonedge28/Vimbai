//! A history's integrity is what the ledger kernel's walk proved. Where no walk was made, it says so rather than claiming one.

use crate::financial_integrity::evidence::ChainEvidence;

pub fn proven(chain: Option<&ChainEvidence>) -> Result<usize, &'static str> {
    match chain {
        Some(walk) if walk.valid => Ok(walk.entries_checked),
        Some(_) => Err("the stamps do not verify"),
        None => Err("the stamps were not walked"),
    }
}
