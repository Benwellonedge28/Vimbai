//! One period of a financial year.

use vimbai_common::temporal::DatePeriod;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FiscalPeriod {
    /// From 1.
    pub number: usize,
    pub days: DatePeriod,
}
