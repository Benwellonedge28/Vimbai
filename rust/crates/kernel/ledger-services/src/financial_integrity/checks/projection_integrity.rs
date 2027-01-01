//! A figure kept outside the journal is current only when it was made from every posted entry and agrees with them account by
//! account.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::lines;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let Some(projections) = &evidence.projections else {
        return Status::Indeterminate("no kept figures were given".into());
    };
    let mut net: BTreeMap<&str, Money> = BTreeMap::new();
    for (_, line) in lines(evidence) {
        let held = net.entry(line.account.as_str()).or_insert_with(Money::zero);
        *held = held.plus(&line.debit).minus(&line.credit);
    }
    let mut problems = Vec::new();
    for projection in projections {
        if projection.through_entries != evidence.journal.posted.len() {
            problems.push(format!(
                "{} was made from {} entries and the journal holds {}",
                projection.name,
                projection.through_entries,
                evidence.journal.posted.len()
            ));
        }
        for (account, kept) in &projection.net_by_account {
            let worked = net
                .get(account.as_str())
                .cloned()
                .unwrap_or_else(Money::zero);
            if worked != *kept {
                problems.push(format!(
                    "{} keeps {} for account {account} and the journal gives {}",
                    projection.name,
                    kept.to_every_place(),
                    worked.to_every_place()
                ));
            }
        }
    }
    Status::of_problems(problems)
}
