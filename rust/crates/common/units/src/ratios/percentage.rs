//! Percent and the finer parts. What the whole is has to be said by whoever uses the figure.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const RATIOS: Table = Table {
    namespace: "ratio",
    prefixes: PrefixPolicy::None,
    source: "ISO 80000-1",
    rows: &[
        (
            "percent",
            "%",
            "percent",
            "percent",
            "ratio",
            "0.01",
            &["per cent"],
        ),
        (
            "per_mille",
            "\u{2030}",
            "per mille",
            "per mille",
            "ratio",
            "0.001",
            &[],
        ),
        (
            "basis_point",
            "bp",
            "basis point",
            "basis points",
            "ratio",
            "0.0001",
            &["bps"],
        ),
        (
            "part_per_million",
            "ppm",
            "part per million",
            "parts per million",
            "ratio",
            "0.000001",
            &[],
        ),
        (
            "part_per_billion",
            "ppb",
            "part per billion",
            "parts per billion",
            "ratio",
            "0.000000001",
            &[],
        ),
    ],
};
