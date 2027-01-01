//! What the ledger needs of a store. Database keeps these promises and tests them; the kernel states them.

pub mod durability_requirements;
pub mod predecessor_requirements;
pub mod sequence_requirements;
pub mod uniqueness_requirements;
