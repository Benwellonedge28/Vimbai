//! What exact decimal work costs: one unit per digit handled. A budget too small gives a refusal, never a shorter, rounded answer.

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

/// The exact sum of `amounts`, charging one unit per digit read.
pub fn exact_sum(amounts: &[Money], budget: &mut WorkBudget) -> Result<Money, LedgerError> {
    let mut total = Money::zero();
    for one in amounts {
        let digits = one.to_every_place().len() as u64;
        budget
            .charge_passing(WorkCost {
                work: digits,
                bytes: 0,
            })
            .map_err(|_| LedgerError::BudgetExhausted)?;
        total = total.plus(one);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enough_room_gives_the_exact_figure_and_too_little_gives_a_refusal_not_a_rounded_one() {
        let amounts = [
            Money::parse("100.456").unwrap(),
            Money::parse("23").unwrap(),
        ];
        let mut enough = WorkBudget::new(WorkCost {
            work: 100,
            bytes: 0,
        });
        assert_eq!(
            exact_sum(&amounts, &mut enough).unwrap(),
            Money::parse("123.456").unwrap()
        );
        let mut short = WorkBudget::new(WorkCost { work: 8, bytes: 0 });
        assert_eq!(
            exact_sum(&amounts, &mut short),
            Err(LedgerError::BudgetExhausted)
        );
    }
}
