//! Each instalment, its day and its amount, adding up to the price exactly.

use vimbai_calendar::arithmetic::{plus_months, MonthEnd};
use vimbai_common::temporal::CivilDate;
use vimbai_common::Money;

use crate::consideration::MonetaryConsideration;
use crate::payment_terms::InstalmentPlan;
use crate::ContractError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instalment {
    pub number: u32,
    pub due: CivilDate,
    pub amount: Money,
}

/// The instalments of a price. Each is an equal share in the currency's own places; what an equal split cannot give out goes a smallest
/// unit at a time to the first instalments, so the parts add back to the price exactly and none is more than one unit from another.
pub fn schedule(
    price: &MonetaryConsideration,
    plan: &InstalmentPlan,
) -> Result<Vec<Instalment>, ContractError> {
    let weights = vec![Money::from_i64(1); plan.count as usize];
    let parts = price.amount.allocate(&weights, price.places);
    let mut found = Vec::with_capacity(parts.len());
    for (at, amount) in parts.into_iter().enumerate() {
        let after = i64::from(plan.every_months) * at as i64;
        let due = plus_months(plan.first_due, after, MonthEnd::Last).map_err(|error| {
            ContractError::Definition(format!("instalment {} has no day: {error}", at + 1))
        })?;
        found.push(Instalment {
            number: at as u32 + 1,
            due,
            amount,
        });
    }
    if Money::sum(found.iter().map(|one| &one.amount)) != price.amount {
        return Err(ContractError::Definition(
            "the instalments do not add up to the price".to_owned(),
        ));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{day, money};

    #[test]
    fn a_hundred_dollars_in_three_parts_adds_back_to_a_hundred_and_the_days_count_from_the_first() {
        let price = MonetaryConsideration::new(money("100.00"), "USD", 2).expect("a price");
        let parts = schedule(
            &price,
            &InstalmentPlan::new(3, day("2027-01-31"), 1).expect("a plan"),
        )
        .expect("a schedule");
        let amounts: Vec<String> = parts.iter().map(|one| one.amount.to_fixed(2)).collect();
        assert_eq!(amounts, ["33.34", "33.33", "33.33"]);
        let days: Vec<String> = parts.iter().map(|one| one.due.to_string()).collect();
        assert_eq!(days, ["2027-01-31", "2027-02-28", "2027-03-31"]);
    }

    #[test]
    fn a_currency_without_cents_is_split_in_whole_units_and_a_finer_price_is_refused() {
        let yen = MonetaryConsideration::new(money("1000"), "JPY", 0).expect("a price");
        let parts = schedule(
            &yen,
            &InstalmentPlan::new(3, day("2027-01-15"), 2).expect("a plan"),
        )
        .expect("a schedule");
        let amounts: Vec<String> = parts.iter().map(|one| one.amount.to_fixed(0)).collect();
        assert_eq!(amounts, ["334", "333", "333"]);
        assert_eq!(parts[2].due, day("2027-05-15"));
        assert!(MonetaryConsideration::new(money("10.5"), "JPY", 0).is_err());
        assert!(MonetaryConsideration::new(money("0"), "USD", 2).is_err());
        assert!(MonetaryConsideration::new(money("10"), "$", 2).is_err());
    }
}
