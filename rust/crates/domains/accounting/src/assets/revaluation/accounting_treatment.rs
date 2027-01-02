//! Revaluation treatment: an increase first reverses earlier decreases charged to profit for the same class, then goes
//! to the reserve; a decrease first uses up that class's reserve, then goes to profit.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Split {
    pub to_profit: Money,
    pub to_reserve: Money,
}

pub fn treat(
    change: &Money,
    reserve_for_class: &Money,
    earlier_decreases_in_profit: &Money,
) -> Split {
    if change.is_negative() {
        let decrease = change.abs();
        let from_reserve = if decrease.minus(reserve_for_class).is_negative() {
            decrease.clone()
        } else {
            reserve_for_class.clone()
        };
        Split {
            to_reserve: from_reserve.negate(),
            to_profit: decrease.minus(&from_reserve).negate(),
        }
    } else {
        let back_to_profit = if change.minus(earlier_decreases_in_profit).is_negative() {
            change.clone()
        } else {
            earlier_decreases_in_profit.clone()
        };
        Split {
            to_profit: back_to_profit.clone(),
            to_reserve: change.minus(&back_to_profit),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increases_and_decreases_meet_earlier_balances_first() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            treat(&money("100"), &Money::zero(), &money("30")),
            Split {
                to_profit: money("30"),
                to_reserve: money("70")
            }
        );
        assert_eq!(
            treat(&money("-50"), &money("20"), &Money::zero()),
            Split {
                to_profit: money("-30"),
                to_reserve: money("-20")
            }
        );
    }
}
