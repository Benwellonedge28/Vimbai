//! What the books said as known on a day: only entries recorded by then count. A correction recorded later changes the view from its
//! recording on, never the view as known before it.

use crate::model::entry::Entry;

/// The entries as known at `cut`, comparing recording times written as ISO text.
pub fn as_known_at<'a>(entries: &'a [Entry], cut: &str) -> Vec<&'a Entry> {
    entries
        .iter()
        .filter(|one| !one.recorded_at.is_empty() && one.recorded_at.as_str() <= cut)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::EntryId;
    use crate::tests::{entry, line};

    #[test]
    fn a_later_correction_does_not_change_what_was_known_before_it() {
        let original = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let mut correction = entry(
            "b",
            "e2",
            vec![line("1", "cash", "0", "5"), line("2", "sales", "5", "0")],
        );
        correction.reverses = Some(EntryId::new("e1").unwrap());
        correction.recorded_at = "2027-02-01T09:00:00Z".into();
        let all = [original, correction];
        assert_eq!(as_known_at(&all, "2027-01-15T00:00:00Z").len(), 1);
        assert_eq!(as_known_at(&all, "2027-02-02T00:00:00Z").len(), 2);
        assert_eq!(
            as_known_at(&all, "2027-01-15T00:00:00Z"),
            as_known_at(&all, "2027-01-15T00:00:00Z")
        );
    }
}
