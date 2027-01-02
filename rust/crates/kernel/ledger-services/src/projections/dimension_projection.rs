//! Figures split by a dimension. A row with no dimension is unassigned; a row whose dimension was withheld is unknown; the two stay
//! apart.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DimensionValue {
    Assigned(String),
    Unassigned,
    Withheld,
}
