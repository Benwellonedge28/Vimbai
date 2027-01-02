//! Entries linked to one transaction by its id. Two transactions of the same amount are not the same transaction.

use crate::journal_read::journal_reader::JournalRecord;

pub fn of_transaction<'a>(
    entries: &'a [JournalRecord],
    transaction: &str,
) -> Vec<&'a JournalRecord> {
    entries
        .iter()
        .filter(|entry| entry.transaction.as_deref() == Some(transaction))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn two_transactions_of_ten_dollars_each_keep_their_own_entries() {
        let line = json!([{"account_number": "1", "debit": "10", "credit": "0"}, {"account_number": "2", "debit": "0", "credit": "10"}]);
        let rows = [
            json!({"id": "J1", "status": "posted", "transaction_id": "T1", "created_at": "1", "lines": line}),
            json!({"id": "J2", "status": "posted", "transaction_id": "T2", "created_at": "2", "lines": line}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let found = of_transaction(&journal.posted, "T1");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reference.id, "J1");
    }
}
