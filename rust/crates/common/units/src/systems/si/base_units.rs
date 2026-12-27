//! The seven basic units. The gram stands for the kilogram, because prefixes are put before the gram.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(super) const SI: &str = "SI Brochure, 9th edition";

pub(crate) const BASE: Table = Table {
    namespace: "si",
    prefixes: PrefixPolicy::Decimal,
    source: SI,
    rows: &[
        (
            "metre",
            "m",
            "metre",
            "metres",
            "length",
            "1",
            &["meter", "meters"],
        ),
        (
            "gram",
            "g",
            "gram",
            "grams",
            "mass",
            "0.001",
            &["gramme", "grammes"],
        ),
        (
            "second",
            "s",
            "second",
            "seconds",
            "duration",
            "1",
            &["sec"],
        ),
        (
            "ampere",
            "A",
            "ampere",
            "amperes",
            "electric_current",
            "1",
            &["amp", "amps"],
        ),
        ("kelvin", "K", "kelvin", "kelvins", "temperature", "1", &[]),
        (
            "mole",
            "mol",
            "mole",
            "moles",
            "amount_of_substance",
            "1",
            &[],
        ),
        (
            "candela",
            "cd",
            "candela",
            "candelas",
            "luminous_intensity",
            "1",
            &[],
        ),
    ],
};
