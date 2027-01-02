//! Accrued expenses: a cost used but not yet billed is recognised on an estimate and matched to the bill when it comes. The
//! accrual stays open until a bill is applied to it.

pub mod recognition;
pub mod settlement;
