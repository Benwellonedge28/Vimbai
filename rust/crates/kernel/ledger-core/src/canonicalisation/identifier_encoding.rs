//! How an identifier is written: its kind byte, then its text. Two identifiers of different kinds with the same text never give the
//! same bytes, and an empty identifier is refused.

use crate::canonicalisation::encoding::Encoder;
use crate::foundation::errors::LedgerError;

pub fn put_identifier(
    out: &mut Encoder<'_>,
    number: u16,
    kind: u8,
    text: &str,
) -> Result<(), LedgerError> {
    if text.is_empty() {
        return Err(LedgerError::Unreadable {
            what: "an identifier",
            said: String::new(),
        });
    }
    out.identifier(number, kind, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{AccountId, EntryId};
    use crate::tests::budget;

    #[test]
    fn an_entry_and_an_account_both_called_one_write_different_bytes() {
        let bytes = |kind| {
            let mut work = budget();
            let mut out = Encoder::new(&mut work);
            put_identifier(&mut out, 1, kind, "1").unwrap();
            out.finish()
        };
        assert_ne!(bytes(EntryId::KIND), bytes(AccountId::KIND));
        let mut work = budget();
        assert!(put_identifier(&mut Encoder::new(&mut work), 1, EntryId::KIND, "").is_err());
    }
}
