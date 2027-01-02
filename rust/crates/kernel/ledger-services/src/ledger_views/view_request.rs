//! A view asked for: the query behind it and the grade wanted.

use crate::foundation::results::Grade;
use crate::queries::request::QueryRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewRequest {
    pub query: QueryRequest,
    pub grade: Grade,
}
