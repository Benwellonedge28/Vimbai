//! Recognition in bookkeeping: the effective date and treatment come from qualified facts. The import timestamp is not the
//! effective date; captured on D+5 with an effective date of D, both dates are reported.

pub struct Dates {
    pub captured: String,
    pub effective: Option<String>,
}

pub fn effective(dates: &Dates) -> Result<&str, String> {
    dates.effective.as_deref().ok_or_else(|| {
        format!(
            "Captured on {}, but no effective date is qualified.",
            dates.captured
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capture_date_is_not_the_effective_date() {
        assert!(effective(&Dates {
            captured: "2027-01-06".into(),
            effective: None
        })
        .is_err());
        assert_eq!(
            effective(&Dates {
                captured: "2027-01-06".into(),
                effective: Some("2027-01-01".into())
            })
            .unwrap(),
            "2027-01-01"
        );
    }
}
