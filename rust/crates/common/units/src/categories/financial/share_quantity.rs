//! Shares, fund units and contracts. Their worth is money and is not known here.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const OWNED: Table = Table {
    namespace: "financial",
    prefixes: PrefixPolicy::None,
    source: "Common usage",
    rows: &[
        ("share", "share", "share", "shares", "shares", "1", &[]),
        (
            "fund_unit",
            "fund unit",
            "fund unit",
            "fund units",
            "fund_units",
            "1",
            &[],
        ),
        (
            "contract",
            "contract",
            "contract",
            "contracts",
            "contracts",
            "1",
            &[],
        ),
    ],
};
