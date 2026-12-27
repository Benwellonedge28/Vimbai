//! Items and groups of them.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const COUNTED: Table = Table {
    namespace: "count",
    prefixes: PrefixPolicy::None,
    source: "Common usage",
    rows: &[
        (
            "item",
            "item",
            "item",
            "items",
            "items",
            "1",
            &[
                "each", "ea", "piece", "pieces", "pc", "pcs", "unit", "units",
            ],
        ),
        ("pair", "pair", "pair", "pairs", "items", "2", &[]),
        ("dozen", "dozen", "dozen", "dozens", "items", "12", &["doz"]),
        ("gross", "gross", "gross", "gross", "items", "144", &[]),
        (
            "ream",
            "ream",
            "ream of 500",
            "reams of 500",
            "items",
            "500",
            &["reams"],
        ),
        (
            "hundred",
            "hundred",
            "hundred",
            "hundreds",
            "items",
            "100",
            &[],
        ),
        (
            "thousand",
            "thousand",
            "thousand",
            "thousands",
            "items",
            "1000",
            &[],
        ),
        (
            "head",
            "head",
            "head of livestock",
            "head of livestock",
            "livestock",
            "1",
            &["animal", "animals"],
        ),
        (
            "person",
            "person",
            "person",
            "people",
            "people",
            "1",
            &["persons", "passenger", "passengers"],
        ),
    ],
};
