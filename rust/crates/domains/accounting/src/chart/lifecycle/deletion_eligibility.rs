//! Deleting an account for good is refused when it has any use, mapping or historical reference, or when that cannot be
//! checked.

pub fn may_delete(usage: Option<bool>, mapped: Option<bool>, referenced: Option<bool>) -> bool {
    matches!(
        (usage, mapped, referenced),
        (Some(false), Some(false), Some(false))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_answer_denies_deletion() {
        assert!(may_delete(Some(false), Some(false), Some(false)));
        assert!(!may_delete(None, Some(false), Some(false)));
        assert!(!may_delete(Some(false), Some(true), Some(false)));
    }
}
