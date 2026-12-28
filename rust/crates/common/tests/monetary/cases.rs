//! Amounts in a currency.

use vimbai_common::errors::CommonError;
use vimbai_common::monetary::arithmetic::add;
use vimbai_common::monetary::conversion::{quantize_amount, to_minor_units};
use vimbai_common::monetary::representation::{write_amount, CurrencyAmount, CurrencyId};
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{QuantizationPolicy, RoundingMode};

use super::{budget, fraction, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    let read = |amount: &str, currency: &str| -> Result<CurrencyAmount, CommonError> {
        let currency = CurrencyId::new(case.text(currency))?;
        Ok(CurrencyAmount::new(
            case.decimal(amount)?.into_money(),
            currency,
        ))
    };
    (|| match case.operation.as_str() {
        "add" => {
            let sum = add(&read("a", "a_currency")?, &read("b", "b_currency")?, budget)?;
            let amount = write_amount(sum.amount(), budget)?;
            Ok(Some(format!("{amount} {}", sum.currency().as_str())))
        }
        "minor_units" => {
            let amount = case.decimal("a")?.into_money();
            let units = to_minor_units(&amount, Scale::new(case.number("places")), budget)?;
            Ok(Some(units.to_string()))
        }
        "round" => {
            let mode = RoundingMode::from_code(case.text("mode"))?;
            let policy = QuantizationPolicy::to_places(Scale::new(case.number("places")), mode);
            let rounded = quantize_amount(&read("a", "a_currency")?, &policy, budget)?;
            let amount = write_amount(rounded.amount().amount(), budget)?;
            Ok(Some(format!(
                "{amount} left {}",
                fraction(rounded.residual())
            )))
        }
        _ => Ok(None),
    })()
    .transpose()
}
