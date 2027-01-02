//! Many accounts looked up at once, each answered or named as missing, in the order asked.

use std::collections::BTreeSet;

pub fn look_up<'a>(asked: &[&'a str], chart: &BTreeSet<String>) -> Vec<(&'a str, bool)> {
    asked
        .iter()
        .map(|account| (*account, chart.contains(*account)))
        .collect()
}
