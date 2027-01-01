//! Breaks between a control account and its members: recorded once, assigned, resolved with evidence, and read back in order. Closing
//! a break is not a ledger effect; a write-off is posted elsewhere and only referred to here.

pub mod assignment;
pub mod history;
pub mod reader;
pub mod record;
pub mod registration;
pub mod resolution;
pub mod write_off_reference;

pub use record::BreakRecord;
