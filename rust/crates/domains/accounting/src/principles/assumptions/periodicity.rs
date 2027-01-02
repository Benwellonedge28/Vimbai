//! Periodicity: observations are allocated to periods of the approved calendar, each half-open (from its first day, up
//! to but not including the next period's). A fiscal year that is not the calendar year never moves the event's date.

pub struct Period {
    pub name: String,
    pub from: String,
    pub until: String,
}

pub fn allocate<'a>(periods: &'a [Period], on: &str) -> Option<&'a Period> {
    periods
        .iter()
        .find(|period| period.from.as_str() <= on && on < period.until.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_open_periods_and_a_july_year() {
        let periods = vec![
            Period {
                name: "FY2027".into(),
                from: "2026-07-01".into(),
                until: "2027-07-01".into(),
            },
            Period {
                name: "FY2028".into(),
                from: "2027-07-01".into(),
                until: "2028-07-01".into(),
            },
        ];
        assert_eq!(allocate(&periods, "2027-01-20").unwrap().name, "FY2027");
        assert_eq!(allocate(&periods, "2027-07-01").unwrap().name, "FY2028");
        assert!(allocate(&periods, "2025-01-01").is_none());
    }
}
