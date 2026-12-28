#![forbid(unsafe_code)]
//! What the international accounting standards ask to be worked out.
//!
//! [`share_based`] is IFRS 2, [`segments`] IFRS 8, [`instruments`] IFRS 9, [`revenue`] IFRS 15, [`lease_accounting`] and
//! [`lease_management`] IFRS 16, [`interim`] IAS 34, and [`provisions`] IAS 37.
//!
//! Every part works in exact decimals and answers amounts as text. Names are used through their own file.

pub mod instruments;
pub mod interim;
pub mod lease_accounting;
pub mod lease_management;
pub mod provisions;
pub mod revenue;
pub mod segments;
pub mod share_based;
