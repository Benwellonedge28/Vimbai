//! Checking a budget before work starts: above zero, and no larger than the device offers.

use super::Budget;
use crate::errors::BookError;

pub fn check(budget: &Budget, device_offers: u64) -> Result<(), BookError> {
    if budget.limit == 0 {
        return Err(BookError::InvalidDescriptor(
            "A budget is above zero.".into(),
        ));
    }
    if budget.limit > device_offers {
        return Err(BookError::BudgetExceeded(
            "The budget is larger than this device offers.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_must_fit_the_device() {
        assert!(check(&Budget::new(10), 100).is_ok());
        assert!(check(&Budget::new(0), 100).is_err());
        assert!(check(&Budget::new(200), 100).is_err());
    }
}
