//! A span of business days: from its first day, up to but not including its end. Two windows that meet do not overlap.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinancialWindow {
    pub from: String,
    pub until: String,
}

impl FinancialWindow {
    pub fn holds(&self, day: &str) -> bool {
        self.from.as_str() <= day && day < self.until.as_str()
    }

    pub fn meets(&self, next: &FinancialWindow) -> bool {
        self.until == next.from
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_day_belongs_to_the_next_window() {
        let march = FinancialWindow {
            from: "2026-03-01".into(),
            until: "2026-04-01".into(),
        };
        assert!(march.holds("2026-03-31"));
        assert!(!march.holds("2026-04-01"));
        assert!(march.meets(&FinancialWindow {
            from: "2026-04-01".into(),
            until: "2026-05-01".into()
        }));
    }
}
