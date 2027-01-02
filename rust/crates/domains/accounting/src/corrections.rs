//! Correction treatment in Accounting. The ledger's journals are never edited, and no right is restored by a correction.
//! An original USD 120 receivable stays as it was; one qualifying USD 40 correction shows USD 80 at a later cut, and an
//! earlier attempt with no receipt is not counted.

pub mod adjustment_intent;
pub mod current_period;
pub mod disclosure;
pub mod error_classification;
pub mod materiality;
pub mod prior_period;
pub mod replacement_intent;
pub mod restatement;
pub mod reversal_intent;
pub mod verification;
