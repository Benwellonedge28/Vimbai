//! Checks on balances that are the kernel's to make: a control account against its members, and the change between two balances.

use vimbai_common::Money;
pub use vimbai_ledger_core::balance_integrity::control_totals::ControlCheck;
pub use vimbai_ledger_core::balance_integrity::exact_delta::Delta;

pub fn control(control: &Money, members: &[Money], complete: bool) -> ControlCheck {
    vimbai_ledger_core::balance_integrity::control_totals::check_control(control, members, complete)
}

pub fn change(before: Option<&Money>, after: Option<&Money>) -> Delta {
    vimbai_ledger_core::balance_integrity::exact_delta::delta(before, after)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_with_members_missing_is_not_judged_and_a_change_from_nothing_known_is_unknown() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            control(&m("10"), &[m("4"), m("6")], true),
            ControlCheck::Agrees
        );
        assert_eq!(
            control(&m("10"), &[m("4")], false),
            ControlCheck::MembersIncomplete
        );
        assert!(matches!(change(None, Some(&m("5"))), Delta::Unknown { .. }));
    }
}
