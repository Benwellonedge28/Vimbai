//! Units of measurement, exact quantities, and turning one into another.
//!
//! Every value is an exact fraction. What cannot be turned into something else without more knowledge, such as litres into kilograms, is
//! refused until that knowledge is handed in.

#![forbid(unsafe_code)]

mod categories;
pub mod conversion;
pub mod custom;
pub mod definition;
pub mod derived;
pub mod dimensions;
pub mod discovery;
mod error;
pub mod formatting;
pub mod identity;
pub mod packaging;
mod parsing;
pub mod prefixes;
pub mod quantities;
mod ratios;
pub mod registry;
mod standards;
mod systems;

pub use error::UnitError;

#[cfg(test)]
mod tests {
    use vimbai_common::validation::{WorkBudget, WorkCost};

    use crate::quantities::Quantity;
    use crate::registry::bundled;

    pub fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 10_000_000,
            bytes: 10_000_000,
        })
    }

    pub fn of(figure: &str, unit: &str) -> Quantity {
        let unit = bundled().read(unit, &mut budget()).expect(unit);
        Quantity::parse(figure, unit, &mut budget()).expect(figure)
    }
}
