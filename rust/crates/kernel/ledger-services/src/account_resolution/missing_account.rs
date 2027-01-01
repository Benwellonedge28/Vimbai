//! "There is no such account" is said only over the whole chart. Over part of it, the honest answer is that it was not found in what
//! was read.

use crate::account_resolution::request::ChartSnapshot;
use crate::account_resolution::result::Resolution;

pub fn not_found(chart: &ChartSnapshot, what: &str) -> Resolution {
    if chart.complete {
        Resolution::Missing(what.to_owned())
    } else {
        Resolution::Unresolved(what.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_chart_can_say_an_account_is_missing() {
        assert!(matches!(
            not_found(&ChartSnapshot::complete(1, vec![]), "x"),
            Resolution::Missing(_)
        ));
        assert!(matches!(
            not_found(&ChartSnapshot::partial(1, vec![]), "x"),
            Resolution::Unresolved(_)
        ));
    }
}
