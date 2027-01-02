//! An account is the one meant: its number and chart edition, and it is in use.

use crate::verification::result::Outcome;

pub fn verify(number: &str, edition: u64, expected: (&str, u64), active: bool) -> Outcome {
    if (number, edition) != expected {
        return Outcome::Fail(format!(
            "account {number} at chart edition {edition} is not the account expected"
        ));
    }
    if !active {
        return Outcome::Fail(format!("account {number} is not in use"));
    }
    Outcome::Pass
}
