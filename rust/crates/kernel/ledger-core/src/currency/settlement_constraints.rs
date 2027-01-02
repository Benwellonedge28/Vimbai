//! Whether an amount owed has been settled. Settlement needs evidence that money moved, named by its owner; an allocation that merely
//! adds up to the amount is not proof it was paid.

use vimbai_common::Money;

use crate::foundation::evidence::EvidenceRef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settlement {
    Settled,
    PartlySettled,
    /// The allocations add up, but nothing shows the money moved.
    NotProven,
    Open,
}

pub fn settlement(owed: &Money, allocations: &[(Money, Option<EvidenceRef>)]) -> Settlement {
    let evidenced = Money::sum(
        allocations
            .iter()
            .filter(|(_, proof)| proof.is_some())
            .map(|(amount, _)| amount),
    );
    let claimed = Money::sum(allocations.iter().map(|(amount, _)| amount));
    if evidenced == *owed {
        Settlement::Settled
    } else if claimed == *owed && evidenced.minus(owed).is_negative() {
        Settlement::NotProven
    } else if evidenced.is_zero() {
        Settlement::Open
    } else {
        Settlement::PartlySettled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;
    use crate::foundation::scope::LedgerScope;
    use crate::foundation::versions::StateEdition;

    #[test]
    fn an_allocation_that_adds_up_without_evidence_is_not_a_settlement() {
        let proof = EvidenceRef {
            owner: "banking".into(),
            scope: LedgerScope::book(BookId::new("b").unwrap()),
            target_edition: StateEdition(1),
            asserts: "bank statement line".into(),
            reference: "st-1".into(),
        };
        let owed = Money::parse("100").unwrap();
        let hundred = Money::parse("100").unwrap();
        let forty = Money::parse("40").unwrap();
        assert_eq!(
            settlement(&owed, &[(hundred.clone(), Some(proof.clone()))]),
            Settlement::Settled
        );
        assert_eq!(settlement(&owed, &[(hundred, None)]), Settlement::NotProven);
        assert_eq!(
            settlement(&owed, &[(forty, Some(proof))]),
            Settlement::PartlySettled
        );
        assert_eq!(settlement(&owed, &[]), Settlement::Open);
    }
}
