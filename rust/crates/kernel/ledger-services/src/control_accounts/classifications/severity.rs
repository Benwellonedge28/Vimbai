//! How serious a break is, by the size of what it leaves unexplained. A lower severity never closes a break.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Minor,
    Material,
}

pub fn of(residual: &Money, material_from: &Money) -> Severity {
    if residual.abs() >= *material_from {
        Severity::Material
    } else {
        Severity::Minor
    }
}
