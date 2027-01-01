//! A transaction under format 1: the operation that asked for it, the entries it is made of, and the editions it relied on. Header: 1
//! purpose, 2 format, 3 digest algorithm, 4 scope, 5 operation, 6 the entries (each under field 0, in order), 7 preconditions (1 record,
//! 2 edition, in key order).

use std::collections::BTreeMap;

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::contract::CanonicalBytes;
use crate::canonicalisation::domain_separation::Purpose;
use crate::canonicalisation::encoding::Encoder;
use crate::canonicalisation::journal_encoding::{entry_record, scope_record, ALGORITHM};
use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::OperationId;
use crate::model::entry::Entry;

pub fn encode_transaction(
    operation: &OperationId,
    entries: &[Entry],
    preconditions: &BTreeMap<String, u64>,
    budget: &mut WorkBudget,
) -> Result<CanonicalBytes, LedgerError> {
    let scope = entries
        .first()
        .map(|one| one.scope.clone())
        .ok_or(LedgerError::TooFewLines)?;
    for one in entries {
        scope.require(&one.scope)?;
    }
    let conditions: Vec<(&String, &u64)> = preconditions.iter().collect();
    let mut out = Encoder::new(budget);
    out.number(1, u64::from(Purpose::Transaction.code()))?;
    out.text(2, FormatVersion::One.name())?;
    out.text(3, ALGORITHM)?;
    scope_record(&mut out, &scope)?;
    out.identifier(5, OperationId::KIND, operation.as_str())?;
    out.list(6, entries, |item, one| entry_record(item, 1, one))?;
    out.list(7, &conditions, |item, (record, edition)| {
        item.text(1, record)?;
        item.number(2, **edition)
    })?;
    Ok(CanonicalBytes::new(
        out.finish(),
        FormatVersion::One,
        Purpose::Transaction,
        scope,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, entry, line};

    #[test]
    fn a_transaction_commits_its_entries_in_order_and_what_it_relied_on() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let two = entry(
            "b",
            "e2",
            vec![line("1", "cash", "3", "0"), line("2", "sales", "0", "3")],
        );
        let op = OperationId::new("op").unwrap();
        let read = BTreeMap::from([("period:2027-01".to_owned(), 4)]);
        let bytes = |entries: &[Entry], read: &BTreeMap<String, u64>| {
            encode_transaction(&op, entries, read, &mut budget()).unwrap()
        };
        let base = bytes(&[one.clone(), two.clone()], &read);
        assert_eq!(base.purpose(), Purpose::Transaction);
        assert_ne!(base, bytes(&[two.clone(), one.clone()], &read));
        assert_ne!(
            base,
            bytes(
                &[one.clone(), two.clone()],
                &BTreeMap::from([("period:2027-01".to_owned(), 5)])
            )
        );
        let elsewhere = entry("c", "e3", one.lines.clone());
        assert!(encode_transaction(&op, &[one, elsewhere], &read, &mut budget()).is_err());
    }
}
