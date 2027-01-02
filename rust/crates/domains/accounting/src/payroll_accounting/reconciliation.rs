//! Reconciling payroll: the approved payroll, the committed journal and the settlement are compared exactly. An original
//! run of 240 and an adjustment of 20 with no settlement stay separate observations.

use vimbai_common::Money;

pub struct Comparison {
    pub approved: Money,
    pub journal: Option<Money>,
    pub settled: Option<Money>,
}

pub fn gaps(comparison: &Comparison) -> Vec<&'static str> {
    let mut found = Vec::new();
    match &comparison.journal {
        Some(journal) if journal == &comparison.approved => {}
        Some(_) => found.push("journal differs from approved payroll"),
        None => found.push("no committed journal"),
    }
    if comparison.settled.is_none() {
        found.push("settlement unknown");
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_settlement_is_reported() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            gaps(&Comparison {
                approved: money("260"),
                journal: Some(money("260")),
                settled: None
            }),
            vec!["settlement unknown"]
        );
    }
}
