//! Greenhouse gases, told as the carbon dioxide that would do the same. How much of it a tonne of another gas is, is not known here.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const CARBON: Table = Table {
    namespace: "environment",
    prefixes: PrefixPolicy::None,
    source: "Greenhouse Gas Protocol",
    rows: &[
        (
            "kilogram_co2e",
            "kgCO2e",
            "kilogram of CO2 equivalent",
            "kilograms of CO2 equivalent",
            "carbon_equivalent",
            "1",
            &["kg CO2e", "kg CO\u{2082}e"],
        ),
        (
            "tonne_co2e",
            "tCO2e",
            "tonne of CO2 equivalent",
            "tonnes of CO2 equivalent",
            "carbon_equivalent",
            "1000",
            &["t CO2e", "t CO\u{2082}e"],
        ),
    ],
};
