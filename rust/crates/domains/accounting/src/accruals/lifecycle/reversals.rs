//! Reversing an accrual: the reversal links to the original journal and its source slice. The original is never erased,
//! and a closed period is never reopened to make room.

pub struct Reversal {
    pub reverses: String,
    pub slice: String,
    pub period: String,
}

pub fn reverse(
    original: &str,
    slice: &str,
    original_period_closed: bool,
    open_period: &str,
    original_period: &str,
) -> Reversal {
    let period = if original_period_closed {
        open_period
    } else {
        original_period
    };
    Reversal {
        reverses: original.into(),
        slice: slice.into(),
        period: period.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_period_is_not_reopened() {
        let reversal = reverse("je-5", "s1", true, "2027-01", "2026-11");
        assert_eq!(
            (reversal.reverses.as_str(), reversal.period.as_str()),
            ("je-5", "2027-01")
        );
        assert_eq!(
            reverse("je-5", "s1", false, "2027-01", "2026-11").period,
            "2026-11"
        );
    }
}
