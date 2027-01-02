//! The plan fixed before any row is read: the filters in normal order. Planning never widens what was asked.

use crate::queries::filters::Filter;
use crate::queries::request::QueryRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub filters: Vec<Filter>,
}

pub fn plan(request: &QueryRequest) -> Plan {
    Plan {
        filters: request.filters.clone(),
    }
}
