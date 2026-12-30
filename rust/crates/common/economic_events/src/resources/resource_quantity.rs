//! A resource and how much of it, in a unit of the Units crate.

use vimbai_units::quantities::Quantity;

use crate::EventError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceLeg {
    /// The resource as its owner refers to it, such as a stock item's name.
    pub resource: String,
    pub quantity: Quantity,
}

impl ResourceLeg {
    pub fn new(resource: &str, quantity: Quantity) -> Result<Self, EventError> {
        if resource.trim().is_empty() {
            return Err(EventError::Definition("say what moved".to_owned()));
        }
        if quantity.is_negative() {
            return Err(EventError::Definition(
                "a quantity that moved is not below nothing; its direction is the event's kind"
                    .to_owned(),
            ));
        }
        Ok(Self {
            resource: resource.trim().to_owned(),
            quantity,
        })
    }
}
