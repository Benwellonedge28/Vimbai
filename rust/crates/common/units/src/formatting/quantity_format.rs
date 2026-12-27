//! A figure in digits.

use vimbai_common::errors::CommonError;
use vimbai_common::foundation::{Name, SemanticEdition};
use vimbai_common::numeric::decimal::{canonical_decimal, CANONICAL_EDITION, CANONICAL_NAME};
use vimbai_common::numeric::precision::{is_representable, Scale};
use vimbai_common::numeric::rounding::{quantize, QuantizationPolicy, RoundingMode};
use vimbai_common::validation::WorkBudget;

use crate::quantities::Quantity;
use crate::UnitError;

/// The digits, and whether they are the whole figure. A kilogram in pounds has digits that never end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub figure: String,
    pub exact: bool,
}

impl Quantity {
    /// Every digit when they fit in `places`. Otherwise rounded to that many, a half to the even digit, and it says so.
    pub fn written(&self, places: Scale, budget: &mut WorkBudget) -> Result<Written, UnitError> {
        let exact = is_representable(self.value(), places, budget)?;
        let decimal = if exact {
            self.value().to_decimal(budget)?
        } else {
            let policy = QuantizationPolicy::to_places(places, RoundingMode::HalfEven);
            quantize(self.value(), &policy, budget)?.into_value()
        };
        let name = Name::new(CANONICAL_NAME).map_err(CommonError::from)?;
        let form = SemanticEdition::new(name, CANONICAL_EDITION).map_err(CommonError::from)?;
        Ok(Written {
            figure: canonical_decimal(&decimal, &form, budget)?,
            exact,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    #[test]
    fn every_digit_is_written_and_rounding_is_said() {
        let written = |quantity: Quantity, places| {
            let places = Scale::try_from_i64(places).expect("a scale");
            let written = quantity.written(places, &mut budget()).expect("digits");
            (written.figure, written.exact)
        };
        assert_eq!(
            written(of("12345678901234567890.125", "kg"), 6),
            ("12345678901234567890.125".into(), true)
        );
        assert_eq!(written(of("1.2345", "kg"), 2), ("1.23".into(), false));
        let pounds = of("1", "kg").convert(of("1", "lb").unit(), &mut budget());
        assert_eq!(
            written(pounds.expect("pounds"), 9),
            ("2.204622622".into(), false)
        );
        assert_eq!(written(of("1000000", "g"), 0), ("1000000".into(), true));
    }
}
