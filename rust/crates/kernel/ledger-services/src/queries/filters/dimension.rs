//! A dimension filter keeps the values asked for; unassigned is asked for by name, and withheld values never match.

use crate::projections::dimension_projection::DimensionValue;

pub fn keeps(wanted: &[DimensionValue], value: &DimensionValue) -> bool {
    *value != DimensionValue::Withheld && wanted.contains(value)
}
