//! What a code names.

use vimbai_common::temporal::CivilDate;

use crate::definition::CurrencyDefinition;

/// The answer to "which currency is this?".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution<'a> {
    Resolved(&'a CurrencyDefinition),
    /// It exists, but was not in use on that day, or is no longer in use when no day was given.
    Historical(Vec<&'a CurrencyDefinition>),
    /// It stands for something other than ordinary money.
    Reserved(&'a CurrencyDefinition),
    Ambiguous(Vec<&'a CurrencyDefinition>),
    Unknown,
}

/// Chooses among the currencies that carry one code. With no day, only a currency without a last day counts as in use.
pub fn resolve<'a>(
    candidates: Vec<&'a CurrencyDefinition>,
    on: Option<CivilDate>,
) -> Resolution<'a> {
    if candidates.is_empty() {
        return Resolution::Unknown;
    }
    let in_use: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|one| match on {
            Some(day) => one.period.includes(day),
            None => one.period.last().is_none(),
        })
        .collect();
    match in_use.as_slice() {
        [] => Resolution::Historical(candidates),
        [one] if one.class.is_ordinary_money() => Resolution::Resolved(one),
        [one] => Resolution::Reserved(one),
        _ => Resolution::Ambiguous(in_use),
    }
}
