//! Partial settlement: only the accepted quantity of the original currency is applied, with its proportional share of the
//! carrying amount. Money that has arrived but has not been accepted leaves the exposure unchanged.

use std::collections::BTreeSet;

use vimbai_common::Money;

use super::super::recognition::initial::Exposure;
use super::realised::realised;

#[derive(Default)]
pub struct Applications(BTreeSet<String>);

#[derive(Debug, PartialEq, Eq)]
pub struct Applied {
    pub consideration: Money,
    pub carrying_portion: Money,
    pub realised: Money,
}

pub fn apply(
    exposure: &mut Exposure,
    applications: &mut Applications,
    application: &str,
    quantity: &Money,
    rate: &Money,
    accepted: bool,
) -> Result<Applied, String> {
    if !accepted {
        return Err("The funds have not been accepted against this exposure.".into());
    }
    if applications.0.contains(application) {
        return Err(format!("{application} has already been applied."));
    }
    if exposure.original.minus(quantity).is_negative() {
        return Err("More is applied than is outstanding.".into());
    }
    let carrying_portion = exposure
        .functional
        .times(quantity)
        .over(&exposure.original)
        .round_half_up(6);
    let consideration = quantity.times(rate);
    let gain = realised(&consideration, &carrying_portion, true);
    exposure.original = exposure.original.minus(quantity);
    exposure.functional = exposure.functional.minus(&carrying_portion);
    applications.0.insert(application.to_owned());
    Ok(Applied {
        consideration,
        carrying_portion,
        realised: gain,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::recognition::initial::recognise;
    use super::*;

    #[test]
    fn unaccepted_funds_change_nothing() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut exposure = recognise(&money("100"), "EUR", &money("1.10"), "q-1");
        assert!(apply(
            &mut exposure,
            &mut Applications::default(),
            "app-9",
            &money("40"),
            &money("1.2"),
            false
        )
        .is_err());
        assert_eq!(exposure.original, money("100"));
    }
}
