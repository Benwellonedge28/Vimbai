//! The kinds of quantity, and what each is made of.

use crate::dimensions::DimensionVector;
use crate::UnitError;

/// The words in lower case keep apart what physics alone would mix: a turning force is not energy, a beat is not a decay, and a tonne
/// of carbon dioxide equivalent is not a tonne of anything.
const KINDS: &[(&str, &str)] = &[
    ("length", "L"),
    ("area", "L2"),
    ("volume", "L3"),
    ("mass", "M"),
    ("duration", "T"),
    ("speed", "L T-1"),
    ("force", "M L T-2"),
    ("pressure", "M L-1 T-2"),
    ("energy", "M L2 T-2"),
    ("torque", "M L2 T-2 torque"),
    ("power", "M L2 T-3"),
    ("frequency", "T-1"),
    ("temperature", "K"),
    ("electric_current", "I"),
    ("electric_charge", "I T"),
    ("voltage", "M L2 T-3 I-1"),
    ("resistance", "M L2 T-3 I-2"),
    ("conductance", "M-1 L-2 T3 I2"),
    ("capacitance", "M-1 L-2 T4 I2"),
    ("inductance", "M L2 T-2 I-2"),
    ("magnetic_flux", "M L2 T-2 I-1"),
    ("magnetic_flux_density", "M T-2 I-1"),
    ("amount_of_substance", "N"),
    ("catalytic_activity", "N T-1"),
    ("luminous_intensity", "J"),
    ("luminous_flux", "J solid_angle"),
    ("illuminance", "J L-2 solid_angle"),
    ("solid_angle", "solid_angle"),
    ("angle", "angle"),
    // a degree is not an exact number of radians
    ("angle_in_radians", "radian"),
    ("radioactivity", "T-1 decay"),
    ("absorbed_dose", "L2 T-2"),
    ("equivalent_dose", "L2 T-2 equivalent_dose"),
    ("information", "bit"),
    ("ratio", ""),
    ("items", "item"),
    ("livestock", "animal"),
    ("people", "person"),
    ("labour", "person T"),
    // how long a working day is depends on the agreement
    ("working_days", "person working_day"),
    ("machine_time", "machine T"),
    // how long a month is depends on the month
    ("calendar", "month"),
    ("shares", "share"),
    ("fund_units", "fund_unit"),
    ("contracts", "contract"),
    ("carbon_equivalent", "M co2e"),
];

/// A name such as `mass`, and its dimensions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantityKind {
    name: String,
    dimensions: DimensionVector,
}

impl QuantityKind {
    pub(crate) fn named(name: &str) -> Result<Self, UnitError> {
        let dimensions = match name.strip_prefix("package ") {
            // a bag, a box and a pallet cannot be turned into each other either
            Some(word) => word,
            None => KINDS
                .iter()
                .find_map(|&(one, dimensions)| (one == name).then_some(dimensions))
                .ok_or_else(|| UnitError::InvalidDefinition(format!("the kind {name:?}")))?,
        };
        Ok(Self {
            name: name.split(' ').next().unwrap_or(name).to_owned(),
            dimensions: DimensionVector::read(dimensions)?,
        })
    }

    /// For a unit that one organisation defines.
    pub(crate) fn of(name: &str, dimensions: DimensionVector) -> Self {
        Self {
            name: name.to_owned(),
            dimensions,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn dimensions(&self) -> &DimensionVector {
        &self.dimensions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_can_be_read_and_is_there_once() {
        for (name, _) in KINDS {
            QuantityKind::named(name).expect(name);
            assert_eq!(KINDS.iter().filter(|one| one.0 == *name).count(), 1);
        }
        assert!(QuantityKind::named("luck").is_err());
    }

    #[test]
    fn what_physics_alone_would_mix_is_kept_apart() {
        for (one, other) in [
            ("torque", "energy"),
            ("frequency", "radioactivity"),
            ("absorbed_dose", "equivalent_dose"),
            ("shares", "livestock"),
            ("mass", "carbon_equivalent"),
            ("angle", "ratio"),
            ("labour", "machine_time"),
            ("package bag", "package box"),
        ] {
            let read = |name| QuantityKind::named(name).expect("a kind").dimensions;
            assert_ne!(read(one), read(other), "{one} and {other}");
        }
    }
}
