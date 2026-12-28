//! Reading what older versions wrote. New records are never written in these forms.

mod deprecated_exports;
mod legacy_decimal;
mod legacy_decimal_text;
mod legacy_identifier;
mod legacy_payload;
mod legacy_rounding;
mod legacy_timestamp;

pub use deprecated_exports::{Moved, MOVED, REMOVED};
pub use legacy_decimal::{legacy_amount, NullMeans};
pub use legacy_decimal_text::{parse_legacy_decimal_text, LegacyDecimal, LegacyFormat};
pub use legacy_identifier::Aliases;
pub use legacy_payload::{legacy_text, LegacyText};
pub use legacy_rounding::{legacy_round, LegacyRounding};
pub use legacy_timestamp::{legacy_local_time, legacy_seconds};
