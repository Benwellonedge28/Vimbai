//! A Book's affiliation with an organisation: the organisation shows it in its list, nothing more. The Book's owner and
//! who may act in it stay as they were.

use crate::contracts::{Binding, Stage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Affiliation {
    pub binding: Binding,
    pub organisation: String,
    pub stage: Stage,
}

/// Whether the affiliation is in effect.
pub fn in_effect(affiliation: &Affiliation, asked: &Binding) -> bool {
    affiliation.binding == *asked && affiliation.stage == Stage::Applied
}

/// Whether being affiliated gives the organisation's members a role in the Book. It does not.
pub fn grants_roles() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn an_affiliation_grants_nothing() {
        let binding = Binding::new(&BookId::parse("b").unwrap(), 1);
        let affiliation = Affiliation {
            binding: binding.clone(),
            organisation: "coop".into(),
            stage: Stage::Applied,
        };
        assert!(in_effect(&affiliation, &binding));
        assert!(!grants_roles());
    }
}
