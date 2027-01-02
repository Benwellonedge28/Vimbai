//! The formats entries have been stamped under, oldest first, and which is used for new entries. Old formats stay readable for ever;
//! only the newest is ever written.

use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;

pub const WRITTEN: FormatVersion = FormatVersion::One;

/// Whether an entry may be written in `format` today.
pub fn may_write(format: FormatVersion) -> Result<(), LedgerError> {
    if format == WRITTEN {
        Ok(())
    } else {
        Err(LedgerError::UnsupportedVersion(format!(
            "{} is read only",
            format.name()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_formats_are_read_and_never_written() {
        assert!(may_write(FormatVersion::One).is_ok());
        assert!(may_write(FormatVersion::LegacyJsonExact).is_err());
        assert!(may_write(FormatVersion::LegacyJsonFloat).is_err());
    }
}
