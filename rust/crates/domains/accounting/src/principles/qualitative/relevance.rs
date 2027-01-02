//! Relevance: the declared reporting purpose and approved population decide what is included. What an audience would
//! prefer is not a reason to leave out required evidence.

pub fn omit(
    item_required: bool,
    audience_prefers_omission: bool,
    approved_population_excludes: bool,
) -> bool {
    let _ = audience_prefers_omission;
    !item_required && approved_population_excludes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_does_not_omit_a_required_item() {
        assert!(!omit(true, true, true));
        assert!(!omit(false, true, false));
        assert!(omit(false, false, true));
    }
}
