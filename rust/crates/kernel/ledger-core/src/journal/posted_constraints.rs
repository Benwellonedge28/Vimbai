//! An entry is shown as posted only when all of it is there, it is in the Book asked about, its status says posted, and a store gave a
//! receipt for it.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::journal::header::Header;
use crate::model::entry::Entry;

pub fn posted_view<'a>(
    entry: &'a Entry,
    header: &Header,
    book: &LedgerScope,
    receipt: Option<&str>,
) -> Result<&'a Entry, LedgerError> {
    book.require(&entry.scope)?;
    if header.line_count != entry.lines.len() || header.identity.entry != entry.id {
        return Err(LedgerError::CoverageMismatch);
    }
    if entry.status != "posted" || receipt.is_none() {
        return Err(LedgerError::Unreadable {
            what: "a posted entry with its receipt",
            said: entry.status.clone(),
        });
    }
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::header::header_of;
    use crate::tests::{entry, line, scope};

    #[test]
    fn an_entry_without_its_receipt_or_with_a_line_missing_is_not_shown_as_posted() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let head = header_of(&one).unwrap();
        assert!(posted_view(&one, &head, &scope("b"), Some("r")).is_ok());
        assert!(posted_view(&one, &head, &scope("b"), None).is_err());
        let mut short = one.clone();
        short.lines.pop();
        assert!(posted_view(&short, &head, &scope("b"), Some("r")).is_err());
    }
}
