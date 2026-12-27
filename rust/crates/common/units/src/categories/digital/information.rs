//! Bits and bytes. A kilobyte is 1,000 bytes and a kibibyte is 1,024.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const INFORMATION: Table = Table {
    namespace: "information",
    prefixes: PrefixPolicy::DecimalAndBinary,
    source: "IEC 80000-13",
    rows: &[
        ("bit", "bit", "bit", "bits", "information", "1", &[]),
        ("byte", "B", "byte", "bytes", "information", "8", &[]),
    ],
};
