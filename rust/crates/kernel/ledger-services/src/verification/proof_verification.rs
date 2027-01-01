//! A proof verified by its owner's verifier, for the kind and coverage it claims and nothing more.

use crate::verification::result::Outcome;

pub fn verify(owner_says: Option<bool>, kind: &str) -> Outcome {
    match owner_says {
        Some(true) => Outcome::Pass,
        Some(false) => Outcome::Fail(format!("the {kind} proof does not verify")),
        None => Outcome::Unavailable(format!("no verifier for {kind} proofs was reached")),
    }
}
