//! The members compared with the control account by the ledger kernel's control check, currency by currency.

use std::collections::BTreeMap;

use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::control_totals::{check_control, ControlCheck};

use crate::foundation::completeness::Completeness;
use crate::subsidiary_ledgers::reader::Member;

pub fn against_control(
    control: &BTreeMap<String, Money>,
    members: &[Member],
    coverage: &Completeness,
) -> BTreeMap<String, ControlCheck> {
    let currencies: std::collections::BTreeSet<&String> = control
        .keys()
        .chain(members.iter().flat_map(|member| member.balances.keys()))
        .collect();
    currencies
        .into_iter()
        .map(|currency| {
            let amounts: Vec<Money> = members
                .iter()
                .filter_map(|member| member.balances.get(currency).cloned())
                .collect();
            let kept = control.get(currency).cloned().unwrap_or_else(Money::zero);
            (
                currency.clone(),
                check_control(&kept, &amounts, *coverage == Completeness::Complete),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_list_of_members_is_not_judged() {
        let member = Member {
            id: "a".into(),
            name: "A".into(),
            control_account: "1100".into(),
            balances: [("USD".to_owned(), Money::parse("5").unwrap())].into(),
        };
        let control: BTreeMap<String, Money> =
            [("USD".to_owned(), Money::parse("5").unwrap())].into();
        assert_eq!(
            against_control(
                &control,
                std::slice::from_ref(&member),
                &Completeness::Complete
            )["USD"],
            ControlCheck::Agrees
        );
        assert_eq!(
            against_control(&control, &[member], &Completeness::Partial)["USD"],
            ControlCheck::MembersIncomplete
        );
    }
}
