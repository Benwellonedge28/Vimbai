//! What a job leaves over.

use vimbai_common::figures::percent;
use vimbai_common::Money;

/// The figures of a job against its contract.
#[derive(Debug, Clone, PartialEq)]
pub struct JobSettlement {
    pub total: Money,
    pub profit: Money,
    /// Hundredths of the contract; a job without a contract value has none.
    pub margin: Option<Money>,
}

pub fn settle(total: &Money, contract: &Money) -> JobSettlement {
    let profit = contract.minus(total);
    JobSettlement {
        margin: percent(&profit, contract),
        total: total.clone(),
        profit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(amount: &str) -> Money {
        Money::parse(amount).unwrap()
    }

    #[test]
    fn the_contract_less_what_it_cost() {
        let settled = settle(&m("2000"), &m("5000"));
        assert_eq!(settled.profit, m("3000"));
        assert_eq!(settled.margin, Some(m("60")));
        assert_eq!(settle(&m("7500"), &m("5000")).margin, Some(m("-50")));
    }

    #[test]
    fn a_small_contract_has_its_own_margin() {
        // one below 1 was once compared with 1
        assert_eq!(settle(&m("0.4"), &m("0.5")).margin, Some(m("20")));
    }

    #[test]
    fn without_a_contract_there_is_no_margin() {
        let settled = settle(&m("10"), &m("0"));
        assert_eq!(settled.profit, m("-10"));
        assert_eq!(settled.margin, None);
    }
}
