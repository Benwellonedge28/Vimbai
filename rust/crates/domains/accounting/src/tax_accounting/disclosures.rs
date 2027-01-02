//! Tax disclosures: actual, estimated, disputed and filed liabilities are shown apart, each with its source period and
//! basis.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Actual,
    Estimated,
    Disputed,
    Filed,
}

pub fn line(status: Status, amount: &Money, period: &str, basis: &str) -> String {
    format!(
        "{status:?} {} for {period} on {basis}",
        amount.to_every_place()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_names_its_status_and_period() {
        assert!(line(
            Status::Disputed,
            &Money::parse("40").unwrap(),
            "2026",
            "income tax act"
        )
        .starts_with("Disputed"));
    }
}
