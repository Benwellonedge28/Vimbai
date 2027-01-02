//! An entry's life: draft, validated, submitted, committed. It is committed only when a store confirms it; validated and submitted are
//! never reported as posted.

pub use crate::transaction::lifecycle::Stage;

pub fn is_posted(stage: &Stage) -> bool {
    stage.receipt().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_confirmed_entry_counts_as_posted() {
        assert!(!is_posted(&Stage::Validated));
        assert!(!is_posted(&Stage::Unknown));
        assert!(is_posted(&Stage::Committed {
            receipt: "r".into()
        }));
    }
}
