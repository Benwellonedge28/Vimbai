//! A Book's history may start under the old stamp and move to format 1. It moves once and never back: a legacy stamp after a format 1
//! entry breaks the history.

use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;

pub fn check_formats(formats: &[FormatVersion]) -> Result<(), LedgerError> {
    let mut moved = false;
    for (at, one) in formats.iter().enumerate() {
        match one {
            FormatVersion::One => moved = true,
            _ if moved => {
                return Err(LedgerError::ChainBroken {
                    sequence: at as u64 + 1,
                    why: "an old stamp after the move to format 1".to_owned(),
                });
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_history_moves_to_format_one_once_and_never_back() {
        use FormatVersion::{LegacyJsonExact, One};
        assert!(check_formats(&[LegacyJsonExact, LegacyJsonExact, One, One]).is_ok());
        assert!(check_formats(&[One, LegacyJsonExact]).is_err());
    }
}
