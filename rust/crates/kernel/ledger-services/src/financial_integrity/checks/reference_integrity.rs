//! Every line posts to an account the chart holds.

use std::collections::BTreeSet;

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::lines;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let unknown: BTreeSet<(String, String)> = lines(evidence)
        .filter(|(_, line)| !evidence.chart.contains(&line.account))
        .map(|(entry, line)| (entry.to_owned(), line.account.clone()))
        .collect();
    Status::of_problems(
        unknown
            .into_iter()
            .map(|(entry, account)| {
                format!("entry {entry} posts to account {account}, which the chart does not hold")
            })
            .collect(),
    )
}
