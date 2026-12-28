//! A table of units, as it is written in this program.

use vimbai_common::numeric::decimal::parse_decimal;
use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::definition::UnitDefinition;
use crate::dimensions::semantic::QuantityKind;
use crate::identity::{UnitDefinitionId, UnitId};
use crate::prefixes::PrefixPolicy;
use crate::UnitError;

/// The key, the sign, the names for one and for many, the kind, the size, and other ways to write it.
///
/// A size is a decimal or a fraction of two decimals. Two of them joined by `+` give the size and the zero of a scale.
pub(crate) type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
);

pub(crate) struct Table {
    pub namespace: &'static str,
    pub prefixes: PrefixPolicy,
    pub source: &'static str,
    pub rows: &'static [Row],
}

pub(crate) fn fraction(text: &str, budget: &mut WorkBudget) -> Result<Rational, UnitError> {
    let (above, below) = text.split_once('/').unwrap_or((text, "1"));
    let mut read = |text: &str| {
        let decimal =
            parse_decimal(text, budget).map_err(|_| UnitError::InvalidNumber(text.to_owned()))?;
        Ok::<_, UnitError>(Rational::from_decimal(&decimal, budget)?)
    };
    let (above, below) = (read(above)?, read(below)?);
    Ok(above.over(&below, budget)?)
}

impl Table {
    pub fn read(&self, budget: &mut WorkBudget) -> Result<Vec<UnitDefinition>, UnitError> {
        let mut all = Vec::with_capacity(self.rows.len());
        for &(key, symbol, one, many, kind, size, aliases) in self.rows {
            let (size, zero) = size
                .split_once('+')
                .map_or((size, None), |(size, zero)| (size, Some(zero)));
            all.push(UnitDefinition {
                id: UnitDefinitionId::new(UnitId::new(self.namespace, key)?, 1)?,
                symbol: symbol.to_owned(),
                one: one.to_owned(),
                many: many.to_owned(),
                aliases: aliases.iter().map(|&one| one.to_owned()).collect(),
                kind: QuantityKind::named(kind)?,
                size: fraction(size, budget)?,
                zero: zero.map(|zero| fraction(zero, budget)).transpose()?,
                prefixes: self.prefixes,
                source: self.source.to_owned(),
            });
        }
        Ok(all)
    }
}
