//! Revisions of one agreement, counted from 1 without a gap, none written twice.

use std::collections::BTreeMap;

use crate::historical::ContractRevision;
use crate::ContractError;

/// Every revision is of the same agreement, numbered 1, 2, 3 without a gap. Two different revisions with one number are a conflict that
/// is reported with both; the order they arrived in does not settle it.
pub fn validate_lineage(revisions: &[ContractRevision]) -> Result<(), ContractError> {
    let Some(first) = revisions.first() else {
        return Err(ContractError::Definition(
            "an agreement has at least one revision".to_owned(),
        ));
    };
    let mut by_number: BTreeMap<u32, &ContractRevision> = BTreeMap::new();
    for one in revisions {
        if one.id.contract() != first.id.contract() {
            return Err(ContractError::Definition(format!(
                "{} is not a revision of {}",
                one.id,
                first.id.contract()
            )));
        }
        if let Some(earlier) = by_number.insert(one.id.revision(), one) {
            if earlier != one {
                return Err(ContractError::Conflict(format!(
                    "two different revisions are numbered {}; both are kept and one must be chosen",
                    one.id
                )));
            }
        }
    }
    for (at, number) in by_number.keys().enumerate() {
        if *number != at as u32 + 1 {
            return Err(ContractError::Definition(format!(
                "revision {} is missing",
                at + 1
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consideration::MonetaryConsideration;
    use crate::historical::terms_on;
    use crate::identity::{ContractId, ContractRevisionId};
    use crate::parties::{Party, PartyRole};
    use crate::payment_terms::InstalmentPlan;
    use crate::terms::SaleTerms;
    use crate::tests::{day, money};

    fn revision(
        owner: &str,
        number: u32,
        from: &str,
        recorded: &str,
        price: &str,
    ) -> ContractRevision {
        ContractRevision {
            id: ContractRevisionId::new(ContractId::new(owner, "C-1").expect("an id"), number)
                .expect("a revision"),
            effective_from: day(from),
            recorded_on: day(recorded),
            terms: SaleTerms {
                parties: vec![
                    Party::new(PartyRole::Seller, "book").expect("a party"),
                    Party::new(PartyRole::Buyer, "customer-7").expect("a party"),
                ],
                price: MonetaryConsideration::new(money(price), "USD", 2).expect("a price"),
                plan: InstalmentPlan::new(6, day("2027-01-31"), 1).expect("a plan"),
                governing_law: None,
                description: "a delivery van".to_owned(),
            }
            .check()
            .expect("terms"),
        }
    }

    #[test]
    fn an_amendment_for_a_later_period_leaves_earlier_days_and_earlier_readers_as_they_were() {
        let revisions = [
            revision("book-1", 1, "2027-01-01", "2026-12-20", "6000.00"),
            revision("book-1", 2, "2027-04-01", "2027-03-10", "5400.00"),
        ];
        validate_lineage(&revisions).expect("a lineage");
        assert_eq!(
            terms_on(&revisions, day("2027-02-15"), day("2027-06-30"))
                .expect("terms")
                .id
                .revision(),
            1
        );
        assert_eq!(
            terms_on(&revisions, day("2027-05-15"), day("2027-06-30"))
                .expect("terms")
                .id
                .revision(),
            2
        );
        assert_eq!(
            terms_on(&revisions, day("2027-05-15"), day("2027-03-01"))
                .expect("terms")
                .id
                .revision(),
            1
        );
        assert!(terms_on(&revisions, day("2026-12-31"), day("2027-06-30")).is_err());
    }

    #[test]
    fn two_owners_with_one_contract_number_are_two_contracts_and_two_revisions_with_one_number_conflict(
    ) {
        let mine = revision("book-1", 1, "2027-01-01", "2026-12-20", "6000.00");
        let theirs = revision("book-2", 1, "2027-01-01", "2026-12-20", "6000.00");
        assert_ne!(mine.id, theirs.id);
        assert!(validate_lineage(&[mine.clone(), theirs]).is_err());
        let rival = revision("book-1", 1, "2027-01-01", "2026-12-21", "5000.00");
        assert!(matches!(
            validate_lineage(&[mine.clone(), rival]),
            Err(ContractError::Conflict(_))
        ));
        let gap = revision("book-1", 3, "2027-05-01", "2027-04-01", "6000.00");
        assert!(validate_lineage(&[mine, gap]).is_err());
    }

    #[test]
    fn a_sale_has_one_seller_and_one_buyer_who_are_not_the_same() {
        let mut terms = revision("book-1", 1, "2027-01-01", "2026-12-20", "6000.00").terms;
        terms.parties[1].reference = "book".to_owned();
        assert!(terms.clone().check().is_err());
        terms.parties.pop();
        assert!(terms.check().is_err());
    }
}
