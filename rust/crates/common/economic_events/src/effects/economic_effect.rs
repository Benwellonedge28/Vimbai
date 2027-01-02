//! The legs of an event, kept apart.

use vimbai_common::Money;

use crate::measurements::MonetaryAmount;
use crate::resources::ResourceLeg;
use crate::EventError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EconomicEffect {
    pub money: Option<MonetaryAmount>,
    pub resources: Vec<ResourceLeg>,
}

impl EconomicEffect {
    /// The money leg, when it is known. A missing or unreadable amount is said to be so, never taken as zero.
    pub fn money_known(&self) -> Result<Option<(&Money, &str)>, EventError> {
        match &self.money {
            None => Ok(None),
            Some(MonetaryAmount::Known { amount, currency }) => Ok(Some((amount, currency))),
            Some(MonetaryAmount::Missing) => Err(EventError::NotDetermined(
                "the amount of money was not given".to_owned(),
            )),
            Some(MonetaryAmount::Invalid(said)) => Err(EventError::NotDetermined(format!(
                "{said:?} is not an amount of money"
            ))),
        }
    }

    /// One figure for the whole event. Money and goods are not added together: with any resource leg this is refused until an owner
    /// values the goods.
    pub fn single_value(&self) -> Result<(Money, String), EventError> {
        if !self.resources.is_empty() {
            return Err(EventError::NotDetermined(
                "money and goods are separate legs; one figure for both needs a valuation of the goods".to_owned(),
            ));
        }
        match self.money_known()? {
            Some((amount, currency)) => Ok((amount.clone(), currency.to_owned())),
            None => Err(EventError::NotDetermined(
                "the event moved no money".to_owned(),
            )),
        }
    }
}
