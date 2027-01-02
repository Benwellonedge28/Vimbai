//! A reference from a Book to a record in another system. It names the system and the record; it does not copy the
//! record or vouch for it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalReference {
    pub system: String,
    pub record: String,
}

pub fn parse(text: &str) -> Option<ExternalReference> {
    let (system, record) = text.split_once(':')?;
    (!system.is_empty() && !record.is_empty()).then(|| ExternalReference {
        system: system.to_owned(),
        record: record.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_names_system_and_record() {
        assert_eq!(parse("bank:txn-9").unwrap().system, "bank");
        assert!(parse("nothing").is_none());
    }
}
