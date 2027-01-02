//! What a query is expected to cost, kept apart from what it did cost.

pub struct Cost {
    pub estimated_rows: Option<usize>,
    pub scanned_rows: usize,
}
