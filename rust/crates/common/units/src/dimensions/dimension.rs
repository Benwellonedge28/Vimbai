//! The things that cannot be made from each other.

/// The seven of the international system, and everything else that must not be mixed: items, shares and animals are all counted, but
/// they are not the same.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dimension {
    Length,
    Mass,
    Time,
    ElectricCurrent,
    Temperature,
    AmountOfSubstance,
    LuminousIntensity,
    Distinct(String),
}

impl Dimension {
    /// `L`, `M`, `T`, `I`, `K`, `N` or `J`, and any other word for a thing of its own.
    pub(super) fn read(text: &str) -> Self {
        match text {
            "L" => Self::Length,
            "M" => Self::Mass,
            "T" => Self::Time,
            "I" => Self::ElectricCurrent,
            "K" => Self::Temperature,
            "N" => Self::AmountOfSubstance,
            "J" => Self::LuminousIntensity,
            other => Self::Distinct(other.to_owned()),
        }
    }
}
