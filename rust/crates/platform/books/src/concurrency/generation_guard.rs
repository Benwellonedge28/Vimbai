//! A draft records the generation it was started on. Seeing a newer generation does not rewrite that record; the draft
//! is checked against it when it is submitted.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub based_on_generation: u64,
}

pub fn observe_newer(draft: &Draft, _newer: u64) -> Draft {
    draft.clone()
}

pub fn still_current(draft: &Draft, current: u64) -> bool {
    draft.based_on_generation == current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_keeps_its_basis() {
        let draft = Draft {
            based_on_generation: 7,
        };
        assert_eq!(observe_newer(&draft, 8).based_on_generation, 7);
        assert!(!still_current(&draft, 8));
    }
}
