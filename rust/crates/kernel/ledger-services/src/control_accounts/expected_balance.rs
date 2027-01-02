//! What the members say the control account should hold, and, kept beside it and not added in, the reconciling items a person approved.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
    pub currency: String,
    pub from_members: Money,
    pub approved_items: Vec<(String, Money)>,
}

impl Expected {
    /// The members' figure with the approved items applied, for a comparison that is asked to include them.
    pub fn with_items(&self) -> Money {
        self.approved_items
            .iter()
            .fold(self.from_members.clone(), |held, (_, amount)| {
                held.plus(amount)
            })
    }
}
