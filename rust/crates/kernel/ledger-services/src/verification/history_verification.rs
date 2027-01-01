//! A history verified by the ledger's walk of its stamps.

use crate::financial_integrity::evidence::ChainEvidence;
use crate::history::verification::proven;
use crate::verification::result::Outcome;

pub fn verify(chain: Option<&ChainEvidence>) -> Outcome {
    match proven(chain) {
        Ok(_) => Outcome::Pass,
        Err(why) if chain.is_none() => Outcome::Unavailable(why.into()),
        Err(why) => Outcome::Fail(why.into()),
    }
}
