//! How much of what was promised has been done, by the events that do it.

use vimbai_common::validation::WorkBudget;
use vimbai_units::quantities::Quantity;

use crate::foundation::EconomicEvent;
use crate::EventError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fulfilment {
    pub promised: Quantity,
    pub done: Quantity,
    pub remaining: Quantity,
}

/// What `doing` events did of what `promise` promised, for one resource in the promise's own unit. A quantity in another unit is
/// refused rather than converted; more done than promised is shown as nothing remaining and the excess is not hidden.
pub fn fulfilment(
    promise: &EconomicEvent,
    doing: &[&EconomicEvent],
    resource: &str,
    budget: &mut WorkBudget,
) -> Result<Fulfilment, EventError> {
    let promised = promise
        .effect
        .resources
        .iter()
        .find(|one| one.resource == resource)
        .map(|one| one.quantity.clone())
        .ok_or_else(|| EventError::Definition(format!("{} promised no {resource}", promise.id)))?;
    let broken = |_| EventError::NotDetermined("the quantities are too large to add".to_owned());
    let mut done = promised
        .value()
        .minus(promised.value(), budget)
        .map_err(broken)?;
    for one in doing {
        if one.id.scope() != promise.id.scope() {
            return Err(EventError::ScopeMismatch(format!(
                "{} is another Book's than {}",
                one.id, promise.id
            )));
        }
        for leg in one
            .effect
            .resources
            .iter()
            .filter(|leg| leg.resource == resource)
        {
            if leg.quantity.unit() != promised.unit() {
                return Err(EventError::NotDetermined(format!(
                    "{} counts {resource} in {} and the promise in {}; one must be converted first",
                    one.id,
                    leg.quantity.unit(),
                    promised.unit()
                )));
            }
            done = done.plus(leg.quantity.value(), budget).map_err(broken)?;
        }
    }
    let left = promised.value().minus(&done, budget).map_err(broken)?;
    let left = if left.numerator() < &0.into() {
        promised
            .value()
            .minus(promised.value(), budget)
            .map_err(broken)?
    } else {
        left
    };
    let unit = promised.unit().clone();
    Ok(Fulfilment {
        done: Quantity::new(done, unit.clone()),
        remaining: Quantity::new(left, unit),
        promised,
    })
}
