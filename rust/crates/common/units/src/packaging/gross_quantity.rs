//! With and without the packaging.

use vimbai_common::validation::WorkBudget;

use crate::quantities::Quantity;
use crate::UnitError;

/// The goods, the packaging, and both together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weighed {
    pub net: Quantity,
    pub tare: Quantity,
    pub gross: Quantity,
}

impl Weighed {
    /// From what the scale says and what the empty package weighs.
    pub fn from_gross(
        gross: Quantity,
        tare: Quantity,
        budget: &mut WorkBudget,
    ) -> Result<Self, UnitError> {
        let net = gross.minus(&tare, budget)?;
        if net.is_negative() || tare.is_negative() {
            return Err(UnitError::InvalidContext(
                "an empty package cannot weigh more than a full one, or less than nothing".into(),
            ));
        }
        Ok(Self { net, tare, gross })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    #[test]
    fn the_packaging_is_taken_off() {
        let weighed = Weighed::from_gross(of("50.4", "kg"), of("400", "g"), &mut budget());
        assert_eq!(weighed.expect("weighed").net, of("50", "kg"));
        assert!(Weighed::from_gross(of("1", "kg"), of("2", "kg"), &mut budget()).is_err());
        assert!(Weighed::from_gross(of("1", "kg"), of("1", "L"), &mut budget()).is_err());
    }
}
