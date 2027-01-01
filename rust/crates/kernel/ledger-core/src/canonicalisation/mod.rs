//! One exact byte string for a checked record, so the same facts always give the same digest. Format 1 is for new records, approved by
//! the owner on 2027-01-01; the formats already in use stay readable through `hash_chain`.

pub mod amount_encoding;
pub mod contract;
pub mod date_encoding;
pub mod dimension_encoding;
pub mod domain_separation;
pub mod encoding;
pub mod field_rules;
pub mod historical_formats;
pub mod identifier_encoding;
pub mod journal_encoding;
pub mod metadata_encoding;
pub mod ordering;
pub mod transaction_encoding;
pub mod verification;
pub mod version;

pub use contract::CanonicalBytes;
pub use domain_separation::Purpose;
pub use version::FormatVersion;
