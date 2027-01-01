//! A chart searched a page at a time, in account-number order, with the search carried in the cursor. The search is only known to have
//! found nothing once every page has been read.

use serde_json::Value;

use crate::account_resolution::request::ChartSnapshot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageOf {
    pub numbers: Vec<String>,
    pub next: Option<String>,
    /// True only on the last page.
    pub exhausted: bool,
}

pub fn page(
    chart: &ChartSnapshot,
    matches: impl Fn(&Value) -> bool,
    after: Option<&str>,
    size: usize,
) -> PageOf {
    let mut numbers: Vec<String> = chart
        .accounts
        .iter()
        .filter(|account| matches(account))
        .filter_map(|account| {
            account
                .get("account_number")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|number| after.is_none_or(|place| number.as_str() > place))
        .collect();
    numbers.sort();
    let more = numbers.len() > size;
    numbers.truncate(size);
    PageOf {
        next: more.then(|| numbers.last().cloned()).flatten(),
        exhausted: !more && chart.complete,
        numbers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nothing_found_is_only_said_on_the_last_page_of_a_whole_chart() {
        let chart = ChartSnapshot::complete(
            1,
            (1..=3)
                .map(|n| json!({"account_number": format!("{n}")}))
                .collect(),
        );
        let first = page(&chart, |_| true, None, 2);
        assert!(!first.exhausted);
        let last = page(&chart, |_| true, first.next.as_deref(), 2);
        assert!(last.exhausted);
        assert!(!page(&ChartSnapshot::partial(1, vec![]), |_| true, None, 2).exhausted);
    }
}
