//! The table.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const US_CUSTOMARY: Table = Table {
    namespace: "us_customary",
    prefixes: PrefixPolicy::None,
    source: "NIST Handbook 44, appendix C",
    rows: &[
        (
            "fluid_ounce",
            "fl oz",
            "US fluid ounce",
            "US fluid ounces",
            "volume",
            "0.0000295735295625",
            &["fluid ounce", "fluid ounces"],
        ),
        (
            "cup",
            "cup",
            "US cup",
            "US cups",
            "volume",
            "0.0002365882365",
            &["cups"],
        ),
        (
            "pint",
            "pt",
            "US liquid pint",
            "US liquid pints",
            "volume",
            "0.000473176473",
            &["pint", "pints"],
        ),
        (
            "quart",
            "qt",
            "US liquid quart",
            "US liquid quarts",
            "volume",
            "0.000946352946",
            &["quart", "quarts"],
        ),
        (
            "gallon",
            "gal",
            "US gallon",
            "US gallons",
            "volume",
            "0.003785411784",
            &["gallon", "gallons"],
        ),
        (
            "bushel",
            "bu",
            "US bushel",
            "US bushels",
            "volume",
            "0.03523907016688",
            &["bushel", "bushels"],
        ),
        // of petroleum: 42 gallons
        (
            "oil_barrel",
            "bbl",
            "oil barrel",
            "oil barrels",
            "volume",
            "0.158987294928",
            &["petroleum barrel", "petroleum barrels"],
        ),
        (
            "hundredweight",
            "cwt",
            "US hundredweight",
            "US hundredweights",
            "mass",
            "45.359237",
            &["hundredweight", "hundredweights", "short hundredweight"],
        ),
        (
            "ton",
            "ton",
            "short ton",
            "short tons",
            "mass",
            "907.18474",
            &["tons", "US ton", "US tons"],
        ),
    ],
};
