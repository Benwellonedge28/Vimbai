//! A row offered for reconciling, from one source at one edition.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    /// The id the other source knows this row by, when it carries one.
    pub source_id: Option<String>,
    pub edition: u64,
    pub day: String,
    pub currency: String,
    pub amount: Money,
    pub reference: String,
}
