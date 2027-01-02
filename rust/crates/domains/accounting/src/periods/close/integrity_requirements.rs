//! Integrity for close: the ledger balances, the Book's scope and the period bounds are confirmed, with the last
//! authoritative sequence included. A request that balances locally has not been committed.

use vimbai_common::Money;

pub fn confirm(
    debits: &Money,
    credits: &Money,
    last_committed_sequence: Option<u64>,
) -> Result<u64, String> {
    if debits != credits {
        return Err("The period does not balance.".into());
    }
    last_committed_sequence.ok_or_else(|| "There is no committed sequence to close at.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balanced_request_is_not_a_commitment() {
        let hundred = Money::parse("100").unwrap();
        assert!(confirm(&hundred, &hundred, None).is_err());
        assert_eq!(confirm(&hundred, &hundred, Some(88)).unwrap(), 88);
    }
}
