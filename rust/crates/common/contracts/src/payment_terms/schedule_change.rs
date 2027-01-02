//! A change of terms part-way through a schedule: the instalments already due stay as they were, and the person making the change
//! chooses how the rest is reshaped.

use vimbai_common::temporal::CivilDate;
use vimbai_common::Money;

use crate::consideration::MonetaryConsideration;
use crate::payment_terms::{schedule, Instalment, InstalmentPlan};
use crate::ContractError;

/// How the instalments not yet due are reshaped when the price or the plan changes. Nothing chooses this for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reshape {
    /// The days stay; the next instalment carries the whole difference, and the ones after it stay as they were.
    CatchUp,
    /// The days stay; what is left is shared equally among the instalments not yet due.
    Spread,
    /// What is left is paid under a new plan: so many instalments, from a first day, so many months apart.
    NewPlan,
}

impl Reshape {
    pub fn key(self) -> &'static str {
        match self {
            Self::CatchUp => "catch_up",
            Self::Spread => "spread",
            Self::NewPlan => "new_plan",
        }
    }

    pub fn read(key: &str) -> Result<Self, ContractError> {
        match key.trim() {
            "catch_up" => Ok(Self::CatchUp),
            "spread" => Ok(Self::Spread),
            "new_plan" => Ok(Self::NewPlan),
            other => Err(ContractError::Unreadable {
                what: "catch_up, spread or new_plan",
                said: other.to_owned(),
            }),
        }
    }
}

/// The schedule after a change that governs from `from`. Instalments of `earlier` due before `from` are kept as they were; the rest of
/// the new price is laid out as `how` says, with `plan` used only for a new plan. The parts always add back to the new price.
pub fn reshape(
    earlier: &[Instalment],
    from: CivilDate,
    price: &MonetaryConsideration,
    how: Reshape,
    plan: &InstalmentPlan,
) -> Result<Vec<Instalment>, ContractError> {
    let kept: Vec<Instalment> = earlier
        .iter()
        .filter(|one| one.due < from)
        .cloned()
        .collect();
    let open: Vec<&Instalment> = earlier.iter().filter(|one| one.due >= from).collect();
    let paid_so_far = Money::sum(kept.iter().map(|one| &one.amount));
    let left = price.amount.minus(&paid_so_far);
    if left.is_negative() {
        return Err(ContractError::Definition(format!(
            "the instalments already due come to {}, more than the new price",
            paid_so_far.to_fixed(price.places)
        )));
    }
    let next_number = kept.len() as u32 + 1;
    let mut found = kept;
    match how {
        Reshape::NewPlan => {
            if plan.first_due < from {
                return Err(ContractError::Definition(format!(
                    "a new plan starts on or after {from}, the day the change governs from"
                )));
            }
            if left.is_zero() {
                return Ok(found);
            }
            let rest = MonetaryConsideration::new(left, &price.currency, price.places)?;
            for one in schedule(&rest, plan)? {
                found.push(Instalment {
                    number: next_number + one.number - 1,
                    ..one
                });
            }
        }
        Reshape::CatchUp | Reshape::Spread if open.is_empty() => {
            return Err(ContractError::Definition(format!(
                "no instalment falls due on or after {from}, so there is nothing to reshape; choose a new plan"
            )));
        }
        Reshape::CatchUp => {
            let after_first = Money::sum(open.iter().skip(1).map(|one| &one.amount));
            let first = left.minus(&after_first);
            if first.is_negative() {
                return Err(ContractError::Definition(
                    "catching up would make the next instalment less than nothing; spread the difference or choose a new plan".to_owned(),
                ));
            }
            for (at, one) in open.iter().enumerate() {
                let amount = if at == 0 {
                    first.clone()
                } else {
                    one.amount.clone()
                };
                found.push(Instalment {
                    number: next_number + at as u32,
                    due: one.due,
                    amount,
                });
            }
        }
        Reshape::Spread => {
            let weights = vec![Money::from_i64(1); open.len()];
            for (at, (one, amount)) in open
                .iter()
                .zip(left.allocate(&weights, price.places))
                .enumerate()
            {
                found.push(Instalment {
                    number: next_number + at as u32,
                    due: one.due,
                    amount,
                });
            }
        }
    }
    if Money::sum(found.iter().map(|one| &one.amount)) != price.amount {
        return Err(ContractError::Definition(
            "the instalments do not add up to the new price".to_owned(),
        ));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{day, money};

    fn six_months() -> Vec<Instalment> {
        let price = MonetaryConsideration::new(money("6000.00"), "USD", 2).expect("a price");
        schedule(
            &price,
            &InstalmentPlan::new(6, day("2027-01-31"), 1).expect("a plan"),
        )
        .expect("a schedule")
    }

    fn amounts(found: &[Instalment]) -> Vec<String> {
        found
            .iter()
            .map(|one| format!("{} {}", one.due, one.amount.to_fixed(2)))
            .collect()
    }

    #[test]
    fn a_lower_price_from_april_is_caught_up_spread_or_paid_under_a_new_plan_as_the_person_chooses()
    {
        let lower = MonetaryConsideration::new(money("5400.00"), "USD", 2).expect("a price");
        let unused = InstalmentPlan::new(1, day("2027-04-30"), 1).expect("a plan");
        let caught_up = reshape(
            &six_months(),
            day("2027-04-01"),
            &lower,
            Reshape::CatchUp,
            &unused,
        )
        .expect("caught up");
        assert_eq!(
            amounts(&caught_up),
            [
                "2027-01-31 1000.00",
                "2027-02-28 1000.00",
                "2027-03-31 1000.00",
                "2027-04-30 400.00",
                "2027-05-31 1000.00",
                "2027-06-30 1000.00",
            ]
        );
        let spread = reshape(
            &six_months(),
            day("2027-04-01"),
            &lower,
            Reshape::Spread,
            &unused,
        )
        .expect("spread");
        assert_eq!(
            &amounts(&spread)[3..],
            [
                "2027-04-30 800.00",
                "2027-05-31 800.00",
                "2027-06-30 800.00"
            ]
        );
        let two_more = InstalmentPlan::new(2, day("2027-05-15"), 1).expect("a plan");
        let renewed = reshape(
            &six_months(),
            day("2027-04-01"),
            &lower,
            Reshape::NewPlan,
            &two_more,
        )
        .expect("a new plan");
        assert_eq!(
            &amounts(&renewed)[3..],
            ["2027-05-15 1200.00", "2027-06-15 1200.00"]
        );
        assert_eq!(renewed.last().map(|one| one.number), Some(5));
    }

    #[test]
    fn a_reshape_that_cannot_add_up_is_refused() {
        let tiny = MonetaryConsideration::new(money("2000.00"), "USD", 2).expect("a price");
        let plan = InstalmentPlan::new(1, day("2027-04-30"), 1).expect("a plan");
        assert!(reshape(
            &six_months(),
            day("2027-04-01"),
            &tiny,
            Reshape::Spread,
            &plan
        )
        .is_err());
        let lower = MonetaryConsideration::new(money("3500.00"), "USD", 2).expect("a price");
        assert!(reshape(
            &six_months(),
            day("2027-04-01"),
            &lower,
            Reshape::CatchUp,
            &plan
        )
        .is_err());
        assert!(reshape(
            &six_months(),
            day("2027-07-01"),
            &lower,
            Reshape::Spread,
            &plan
        )
        .is_err());
        let early = InstalmentPlan::new(1, day("2027-03-01"), 1).expect("a plan");
        assert!(reshape(
            &six_months(),
            day("2027-04-01"),
            &lower,
            Reshape::NewPlan,
            &early
        )
        .is_err());
        assert!(Reshape::read("whatever").is_err());
    }
}
