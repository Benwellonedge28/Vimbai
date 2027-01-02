//! Each row added costs a step; the total stays exact whatever the budget does.

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;

use crate::resource_management::exhaustion::Exhausted;

pub fn sum(amounts: &[Money], budget: &mut WorkBudget) -> Result<Money, Exhausted> {
    let mut total = Money::zero();
    for (at, amount) in amounts.iter().enumerate() {
        budget
            .charge(WorkCost { work: 1, bytes: 0 })
            .map_err(|_| Exhausted::Steps { after: at })?;
        total = total.plus(amount);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource_management::budget::of;

    #[test]
    fn running_out_says_how_far_it_got_and_gives_no_total() {
        let amounts: Vec<Money> = (0..5).map(|_| Money::parse("1").unwrap()).collect();
        assert_eq!(
            sum(&amounts, &mut of(10, 0)).unwrap(),
            Money::parse("5").unwrap()
        );
        assert_eq!(
            sum(&amounts, &mut of(3, 0)),
            Err(Exhausted::Steps { after: 3 })
        );
    }
}
