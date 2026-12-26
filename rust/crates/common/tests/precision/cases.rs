//! Digits that never end, and rounding that is always asked for.

use vimbai_common::errors::CommonError;
use vimbai_common::numeric::approximation::square_root;
use vimbai_common::numeric::decimal::divide_decimal;
use vimbai_common::numeric::fractions::Rational;
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{quantize, QuantizationPolicy, RoundingMode};

use super::{budget, fraction, written, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    let mut quotient = || -> Result<Rational, CommonError> {
        divide_decimal(&case.decimal("a")?, &case.decimal("b")?, budget)
    };
    (|| match case.operation.as_str() {
        "write_quotient" => {
            let quotient = quotient()?;
            written(&quotient.to_decimal(&mut super::budget())?).map(Some)
        }
        "round_quotient" => {
            let mode = RoundingMode::from_code(case.text("mode"))?;
            let policy = QuantizationPolicy::to_places(Scale::new(case.number("places")), mode);
            let rounded = quantize(&quotient()?, &policy, &mut super::budget())?;
            let left = fraction(rounded.residual());
            Ok(Some(format!("{} left {left}", written(rounded.value())?)))
        }
        // the published digits have to be inside, and the two ends as close as asked
        "square_root" => {
            let places: u16 = case.number("places");
            let budget = &mut super::budget();
            let answer = square_root(&case.decimal("a")?, places, budget)?;
            let inside = answer.contains(&case.decimal("published")?, budget)?;
            Ok(Some(if inside { "inside" } else { "outside" }.to_string()))
        }
        _ => Ok(None),
    })()
    .transpose()
}
