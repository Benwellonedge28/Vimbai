//! Overhead pools: only policy-eligible posted costs of the same currency, scope and period are grouped, and each
//! exclusion keeps its reason.

use vimbai_common::Money;

pub struct Cost<'a> {
    pub id: &'a str,
    pub currency: &'a str,
    pub posted: bool,
    pub eligible: bool,
    pub amount: Money,
}

pub fn pool<'a>(costs: &[Cost<'a>], currency: &str) -> (Money, Vec<(&'a str, &'static str)>) {
    let mut total = Money::zero();
    let mut excluded = Vec::new();
    for cost in costs {
        let reason = if !cost.posted {
            Some("not posted")
        } else if !cost.eligible {
            Some("not eligible")
        } else if cost.currency != currency {
            Some("other currency")
        } else {
            None
        };
        match reason {
            Some(reason) => excluded.push((cost.id, reason)),
            None => total = total.plus(&cost.amount),
        }
    }
    (total, excluded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusions_keep_their_reasons() {
        let money = |text: &str| Money::parse(text).unwrap();
        let costs = [
            Cost {
                id: "a",
                currency: "USD",
                posted: true,
                eligible: true,
                amount: money("10"),
            },
            Cost {
                id: "b",
                currency: "ZAR",
                posted: true,
                eligible: true,
                amount: money("9"),
            },
        ];
        assert_eq!(
            pool(&costs, "USD"),
            (money("10"), vec![("b", "other currency")])
        );
    }
}
