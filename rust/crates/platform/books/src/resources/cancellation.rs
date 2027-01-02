//! Cancelling long work on a Book between steps. Steps already finished keep their results; the cancelled work is
//! reported as stopped, with the last step it finished.

pub use crate::container::streaming::cancellation::Cancel;

pub fn last_finished(steps_done: &[&str]) -> Option<String> {
    steps_done.last().map(|step| (*step).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cancelled_run_names_its_last_step() {
        let cancel = Cancel::default();
        cancel.cancel();
        assert!(cancel.check().is_err());
        assert_eq!(
            last_finished(&["record_book", "record_owner"]),
            Some("record_owner".into())
        );
    }
}
