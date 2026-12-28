//! One unit.

use std::collections::BTreeSet;

use vimbai_common::numeric::fractions::Rational;

use crate::dimensions::semantic::QuantityKind;
use crate::identity::UnitDefinitionId;
use crate::prefixes::PrefixPolicy;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitDefinition {
    pub id: UnitDefinitionId,
    /// `kg`.
    pub symbol: String,
    /// `kilogram`, and `kilograms` for any number but one.
    pub one: String,
    pub many: String,
    /// Other ways to write it.
    pub aliases: BTreeSet<String>,
    pub kind: QuantityKind,
    /// How many of the basic unit of its dimensions one of it is. For a mass that is the kilogram.
    pub size: Rational,
    /// What a reading of zero is in the basic unit, for a scale that does not begin at nothing, such as degrees Celsius.
    pub zero: Option<Rational>,
    pub prefixes: PrefixPolicy,
    pub source: String,
}
