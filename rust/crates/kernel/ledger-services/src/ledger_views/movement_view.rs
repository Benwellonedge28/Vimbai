//! Movements with what made them: an original, a reversal or an adjustment, by the module that posted them.

use crate::queries::Row;

pub fn kind(row: &Row, reversal_module: &str) -> &'static str {
    if row.source == reversal_module {
        "reversal"
    } else if row.source.to_lowercase().contains("adjust") {
        "adjustment"
    } else {
        "original"
    }
}
