//! Financing flows: classified by the governed capital and financing events, and counted only on actual cash evidence.

use vimbai_common::Money;

pub struct FinancingEvent {
    pub kind: String,
    pub cash: Option<Money>,
}

pub fn financing(events: &[FinancingEvent]) -> Money {
    events
        .iter()
        .filter(|event| {
            matches!(
                event.kind.as_str(),
                "borrowing" | "repayment" | "share_issue" | "dividend_paid"
            )
        })
        .filter_map(|event| event.cash.clone())
        .fold(Money::zero(), |sum, cash| sum.plus(&cash))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_declared_dividend_is_not_a_cash_flow_until_paid() {
        let money = |text: &str| Money::parse(text).unwrap();
        let events = vec![
            FinancingEvent {
                kind: "borrowing".into(),
                cash: Some(money("1000")),
            },
            FinancingEvent {
                kind: "dividend_paid".into(),
                cash: None,
            },
            FinancingEvent {
                kind: "dividend_paid".into(),
                cash: Some(money("-100")),
            },
        ];
        assert_eq!(financing(&events), money("900"));
    }
}
