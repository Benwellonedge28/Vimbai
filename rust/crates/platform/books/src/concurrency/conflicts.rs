//! Two edits to the same field at once. Both values are kept with the revision each was made against; the one shown
//! last is not chosen by being shown last.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub value: Value,
    pub based_on_revision: u32,
    pub by: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Resolution {
    /// Only one edit was made against the current revision.
    Accepted(Candidate),
    /// Both edits were made against the same revision: both are kept until someone chooses.
    Conflict(Vec<Candidate>),
}

pub fn resolve(current_revision: u32, candidates: Vec<Candidate>) -> Resolution {
    let current: Vec<Candidate> = candidates
        .into_iter()
        .filter(|one| one.based_on_revision == current_revision)
        .collect();
    if let [only] = current.as_slice() {
        Resolution::Accepted(only.clone())
    } else {
        Resolution::Conflict(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn two_edits_on_one_revision_both_stay() {
        let a = Candidate {
            value: json!("Stall"),
            based_on_revision: 3,
            by: "rudo".into(),
        };
        let b = Candidate {
            value: json!("Market stall"),
            based_on_revision: 3,
            by: "tariro".into(),
        };
        match resolve(3, vec![a.clone(), b.clone()]) {
            Resolution::Conflict(kept) => assert_eq!(kept, [a.clone(), b]),
            other => panic!("{other:?}"),
        }
        assert_eq!(resolve(3, vec![a.clone()]), Resolution::Accepted(a));
    }
}
