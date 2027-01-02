//! The order checks run in: every check after the ones it needs, the same order every time, with the rule edition recorded.

use std::collections::BTreeSet;

use crate::financial_integrity::check_catalogue::{Check, EDITION};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub edition: u64,
    pub order: Vec<Check>,
}

pub fn plan(wanted: &BTreeSet<Check>) -> Plan {
    let mut order: Vec<Check> = Vec::new();
    fn place(check: Check, order: &mut Vec<Check>) {
        if order.contains(&check) {
            return;
        }
        for needed in check.needs() {
            if *needed != check {
                place(*needed, order);
            }
        }
        order.push(check);
    }
    for check in wanted {
        place(*check, &mut order);
    }
    Plan {
        edition: EDITION,
        order,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_comes_after_what_it_needs() {
        let planned = plan(&[Check::TrialBalance].into_iter().collect());
        let at = |check| planned.order.iter().position(|one| *one == check).unwrap();
        assert!(at(Check::JournalStructure) < at(Check::JournalBalance));
        assert!(at(Check::JournalBalance) < at(Check::TrialBalance));
        assert!(at(Check::ReferenceIntegrity) < at(Check::TrialBalance));
    }
}
