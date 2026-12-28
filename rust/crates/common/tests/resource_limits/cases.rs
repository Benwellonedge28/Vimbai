//! Work that is refused before it is done.

use vimbai_common::numeric::approximation::read_finite;
use vimbai_common::numeric::decimal::{multiply_decimal, parse_decimal};
use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::{Cancellation, WorkBudget, WorkCost};

use super::{written, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let limit = WorkCost {
        work: case.number("work"),
        bytes: case.number("bytes"),
    };
    let budget = &mut WorkBudget::new(limit);
    (|| match case.operation.as_str() {
        "expand_exponent" => {
            let value = read_finite(case.text("value"), budget)?;
            let value = Rational::from_decimal(&value, budget)?;
            Ok(Some(value.numerator().to_string()))
        }
        "square" => {
            let value = parse_decimal(&case.text("digit").repeat(case.number("times")), budget)?;
            multiply_decimal(&value, &value, budget)?;
            Ok(Some("done".to_string()))
        }
        "cancelled" => {
            let cancellation = Cancellation::default();
            let budget = &mut WorkBudget::cancellable(limit, cancellation.clone());
            cancellation.cancel();
            written(&parse_decimal(case.text("value"), budget)?).map(Some)
        }
        _ => Ok(None),
    })()
    .transpose()
}
