//! The accounting basis, chart edition, currency and period a figure was stated under. Two figures equal in amount and period are
//! still not added when any of the rest differs; none of it is defaulted.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinancialContext {
    pub basis: String,
    pub chart_edition: u64,
    pub currency: String,
    pub period: String,
}

impl FinancialContext {
    /// What differs between two contexts, by name; empty when they may be combined.
    pub fn differences(&self, other: &FinancialContext) -> Vec<&'static str> {
        let mut found = Vec::new();
        if self.basis != other.basis {
            found.push("basis");
        }
        if self.chart_edition != other.chart_edition {
            found.push("chart edition");
        }
        if self.currency != other.currency {
            found.push("currency");
        }
        if self.period != other.period {
            found.push("period");
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_views_in_different_currencies_report_the_difference() {
        let one = FinancialContext {
            basis: "accrual".into(),
            chart_edition: 1,
            currency: "USD".into(),
            period: "2026-12".into(),
        };
        let two = FinancialContext {
            currency: "ZWG".into(),
            ..one.clone()
        };
        assert_eq!(one.differences(&two), vec!["currency"]);
        assert!(one.differences(&one).is_empty());
    }
}
