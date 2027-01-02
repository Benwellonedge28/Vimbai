//! Corrections read back and judged: reversals, adjustments and reclassifications, each tied to the original it corrects, in the
//! order recorded, and what remains of the original after them. Corrections are made in Accounting and checked by the ledger kernel;
//! nothing here makes or approves one.

pub mod adjustment_journal;
pub mod approval_reference;
pub mod correction_chain;
pub mod correction_reference;
pub mod cumulative_effect;
pub mod historical_impact;
pub mod original_journal;
pub mod policy_reference;
pub mod reader;
pub mod reclassification_journal;
pub mod remaining_effect;
pub mod reversal_journal;
pub mod verification;

pub use correction_reference::{CorrectionKind, CorrectionRef};
