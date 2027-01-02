//! When a fact counts in the books and when it was recorded are two times: a March sale recorded in April belongs to March, and a
//! read "as recorded by 31 March" does not see it. Both are carried; neither stands for the other.

use vimbai_common::dates::{on_or_after, on_or_before};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemporalContext {
    /// The business days a read covers, both ends included.
    pub effective_from: Option<String>,
    pub effective_until: Option<String>,
    /// Only what was recorded on or before this day.
    pub recorded_by: Option<String>,
}

impl TemporalContext {
    /// Whether a fact effective on `effective` and recorded on `recorded` is inside this context.
    pub fn includes(&self, effective: &str, recorded: &str) -> bool {
        self.effective_from
            .as_deref()
            .is_none_or(|first| on_or_after(effective, first))
            && self
                .effective_until
                .as_deref()
                .is_none_or(|last| on_or_before(effective, last))
            && self
                .recorded_by
                .as_deref()
                .is_none_or(|last| on_or_before(recorded, last))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_march_sale_recorded_in_april_is_march_but_not_recorded_by_march() {
        let march = TemporalContext {
            effective_from: Some("2026-03-01".into()),
            effective_until: Some("2026-03-31".into()),
            recorded_by: None,
        };
        assert!(march.includes("2026-03-15", "2026-04-02"));
        let as_recorded = TemporalContext {
            recorded_by: Some("2026-03-31".into()),
            ..march
        };
        assert!(!as_recorded.includes("2026-03-15", "2026-04-02"));
    }
}
