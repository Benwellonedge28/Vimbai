//! Completion: having every piece of required evidence is one thing, and the ledger accepting the posting is another.
//! Work that has only part of either stays pending or unknown.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    EvidencePartial,
    EvidenceComplete,
    Posted,
    Unknown,
}

pub fn completion(required: &[&str], held: &[&str], posting: Option<bool>) -> Completion {
    if !required.iter().all(|kind| held.contains(kind)) {
        return Completion::EvidencePartial;
    }
    match posting {
        Some(true) => Completion::Posted,
        Some(false) => Completion::EvidenceComplete,
        None => Completion::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_evidence_is_not_a_posting() {
        assert_eq!(
            completion(&["a", "b"], &["a"], Some(true)),
            Completion::EvidencePartial
        );
        assert_eq!(
            completion(&["a"], &["a"], Some(false)),
            Completion::EvidenceComplete
        );
        assert_eq!(completion(&["a"], &["a"], None), Completion::Unknown);
        assert_eq!(completion(&["a"], &["a"], Some(true)), Completion::Posted);
    }
}
