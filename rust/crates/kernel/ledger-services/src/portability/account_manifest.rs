//! The accounts in a package by number and chart edition.

use std::collections::BTreeSet;

pub fn of(chart: &BTreeSet<String>, edition: u64) -> Vec<(String, u64)> {
    chart
        .iter()
        .map(|account| (account.clone(), edition))
        .collect()
}
