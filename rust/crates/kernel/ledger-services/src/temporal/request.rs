//! A question about time names both the business days it is about and the recorded cut it is asked at.

use crate::temporal::financial_window::FinancialWindow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemporalRequest {
    pub effective: FinancialWindow,
    pub known_by: String,
}
