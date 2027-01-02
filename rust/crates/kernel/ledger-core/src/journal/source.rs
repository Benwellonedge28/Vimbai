//! Where an entry came from: the source system, the record's id there and its revision. A message saying it was received is not the
//! source's approval of it.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntrySource {
    pub namespace: String,
    pub id: String,
    pub revision: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceSignal {
    Received,
    Approved,
}

pub fn approved(source: &EntrySource, signal: SourceSignal) -> Result<&EntrySource, LedgerError> {
    match signal {
        SourceSignal::Approved => Ok(source),
        SourceSignal::Received => Err(LedgerError::Unreadable {
            what: "the source's approval",
            said: source.id.clone(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn being_received_is_not_being_approved() {
        let invoice = EntrySource {
            namespace: "sales".into(),
            id: "inv-9".into(),
            revision: 2,
        };
        assert!(approved(&invoice, SourceSignal::Received).is_err());
        assert!(approved(&invoice, SourceSignal::Approved).is_ok());
    }
}
