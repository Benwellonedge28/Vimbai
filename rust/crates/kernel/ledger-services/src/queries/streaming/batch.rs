//! Rows in batches of a size, in order.

use crate::queries::result::Row;

pub fn batches(rows: &[Row], size: usize) -> Vec<&[Row]> {
    rows.chunks(size.max(1)).collect()
}
