//! More than one account answering is a question for a person, not a choice for the engine: every candidate is kept and named, and
//! none is taken because it came first.

use crate::account_resolution::candidates::{ordered, Candidate};
use crate::account_resolution::result::Resolution;

pub fn settle(found: Vec<Candidate>) -> Option<Resolution> {
    let found = ordered(found);
    match found.len() {
        0 => None,
        1 => None,
        _ => Some(Resolution::Ambiguous(found)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_eligible_accounts_are_an_ambiguity_and_one_is_not() {
        let one = Candidate {
            number: "4000".into(),
            name: "Sales".into(),
            reason: "role".into(),
        };
        let two = Candidate {
            number: "4100".into(),
            name: "Sales 2".into(),
            reason: "role".into(),
        };
        assert!(
            matches!(settle(vec![two.clone(), one.clone()]), Some(Resolution::Ambiguous(found)) if found[0] == one)
        );
        assert!(settle(vec![two]).is_none());
    }
}
