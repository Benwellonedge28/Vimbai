//! One unit, or several with their powers.

use std::fmt;
use std::sync::Arc;

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use crate::definition::UnitDefinition;
use crate::dimensions::DimensionVector;
use crate::identity::UnitDefinitionId;
use crate::UnitError;

/// The unit of a quantity. A plain number has none in it.
#[derive(Clone, Debug)]
pub struct Unit {
    /// In the order they were written, each once, never with a power of zero.
    terms: Vec<(Arc<UnitDefinition>, i8)>,
    dimensions: DimensionVector,
    size: Rational,
}

/// The same parts, in any order.
impl PartialEq for Unit {
    fn eq(&self, other: &Self) -> bool {
        self.terms.len() == other.terms.len()
            && self
                .terms
                .iter()
                .all(|(unit, power)| other.power_of(&unit.id) == *power)
    }
}

impl Eq for Unit {}

impl Unit {
    pub fn number() -> Self {
        Self {
            terms: Vec::new(),
            dimensions: DimensionVector::default(),
            size: Rational::from_integer(1.into()),
        }
    }

    pub fn single(unit: Arc<UnitDefinition>) -> Self {
        Self {
            dimensions: unit.kind.dimensions().clone(),
            size: unit.size.clone(),
            terms: vec![(unit, 1)],
        }
    }

    /// This, combined with `other` to a power: 1 multiplies and −1 divides.
    pub fn with(
        &self,
        other: &Self,
        power: i8,
        budget: &mut WorkBudget,
    ) -> Result<Self, UnitError> {
        let mut terms = self.terms.clone();
        for (unit, theirs) in &other.terms {
            let raised = theirs
                .checked_mul(power)
                .ok_or(UnitError::InvalidExponent)?;
            match terms.iter_mut().find(|(one, _)| one.id == unit.id) {
                Some((_, own)) => {
                    *own = own.checked_add(raised).ok_or(UnitError::InvalidExponent)?;
                }
                None => terms.push((Arc::clone(unit), raised)),
            }
        }
        terms.retain(|(_, power)| *power != 0);
        let mut size = self.size.clone();
        for _ in 0..power.unsigned_abs() {
            size = if power > 0 {
                size.times(&other.size, budget)?
            } else {
                size.over(&other.size, budget)?
            };
        }
        Ok(Self {
            terms,
            dimensions: self.dimensions.with(&other.dimensions, power)?,
            size,
        })
    }

    fn power_of(&self, id: &UnitDefinitionId) -> i8 {
        let mut all = self.terms.iter();
        all.find_map(|(unit, power)| (unit.id == *id).then_some(*power))
            .unwrap_or(0)
    }

    pub fn terms(&self) -> impl Iterator<Item = (&UnitDefinition, i8)> {
        self.terms
            .iter()
            .map(|(unit, power)| (unit.as_ref(), *power))
    }

    /// The unit itself when it is not made of others.
    pub fn alone(&self) -> Option<&UnitDefinition> {
        match self.terms.as_slice() {
            [(unit, 1)] => Some(unit),
            _ => None,
        }
    }

    pub fn dimensions(&self) -> &DimensionVector {
        &self.dimensions
    }

    /// How many of the basic units one of this is.
    pub fn size(&self) -> &Rational {
        &self.size
    }

    /// What to keep in a record: every identity with its edition, such as `si/kilogram@1 metric/hectare@1^-1`.
    pub fn reference(&self) -> String {
        let one = |(unit, power): &(Arc<UnitDefinition>, i8)| match power {
            1 => unit.id.to_string(),
            power => format!("{}^{power}", unit.id),
        };
        self.terms.iter().map(one).collect::<Vec<_>>().join(" ")
    }
}

/// `kg/ha`, `m^3`, `1/s`.
impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for (unit, power) in self.terms.iter().filter(|(_, power)| *power > 0) {
            f.write_str(if first { "" } else { "*" })?;
            write_power(f, unit, *power)?;
            first = false;
        }
        for (unit, power) in self.terms.iter().filter(|(_, power)| *power < 0) {
            f.write_str(if first { "1/" } else { "/" })?;
            write_power(f, unit, power.saturating_neg())?;
            first = false;
        }
        Ok(())
    }
}

fn write_power(f: &mut fmt::Formatter<'_>, unit: &UnitDefinition, power: i8) -> fmt::Result {
    f.write_str(&unit.symbol)?;
    if power == 1 {
        Ok(())
    } else {
        write!(f, "^{power}")
    }
}
