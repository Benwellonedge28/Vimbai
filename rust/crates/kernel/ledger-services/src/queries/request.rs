//! A query asked for: its filters, in a normal order. No filter means every line; a filter that selects nothing selects nothing.

use crate::queries::filters::Filter;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryRequest {
    pub filters: Vec<Filter>,
}

impl QueryRequest {
    pub fn new(mut filters: Vec<Filter>) -> Self {
        filters.sort_by_key(Filter::tag);
        Self { filters }
    }
}
