//! A device's balance in two parts: what the ledger confirmed, and what the device adds of its own. They are never added into one
//! confirmed figure.

use vimbai_common::Money;

use crate::offline_verification::confirmation_status::Confirmation;
use crate::offline_verification::pending_movements::Pending;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalBalance {
    pub confirmed: Money,
    pub provisional: Money,
}

pub fn of(confirmed: &Money, pending: &[Pending], account: &str, currency: &str) -> LocalBalance {
    let provisional = pending
        .iter()
        .filter(|one| {
            one.account == account && one.currency == currency && one.status < Confirmation::Posted
        })
        .fold(Money::zero(), |held, one| held.plus(&one.amount));
    LocalBalance {
        confirmed: confirmed.clone(),
        provisional,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_not_yet_posted_stays_provisional() {
        let pending = [
            Pending {
                operation: "o1".into(),
                account: "1000".into(),
                currency: "USD".into(),
                amount: Money::parse("5").unwrap(),
                status: Confirmation::SavedLocally,
            },
            Pending {
                operation: "o2".into(),
                account: "1000".into(),
                currency: "USD".into(),
                amount: Money::parse("7").unwrap(),
                status: Confirmation::Posted,
            },
        ];
        let found = of(&Money::parse("100").unwrap(), &pending, "1000", "USD");
        assert_eq!(found.confirmed, Money::parse("100").unwrap());
        assert_eq!(found.provisional, Money::parse("5").unwrap());
    }
}
