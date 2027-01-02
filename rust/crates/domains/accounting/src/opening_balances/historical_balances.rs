//! Historical balances: the original source position and its period unit are kept with their scope, even when no history
//! behind them was available.

pub struct Historical<'a> {
    pub source: &'a str,
    pub period_unit: &'a str,
    pub scope: &'a str,
    pub detail_available: bool,
}

pub fn describe(balance: &Historical) -> String {
    let detail = if balance.detail_available {
        "with detail"
    } else {
        "balance only, no detail"
    };
    format!(
        "{} {} {} ({detail})",
        balance.source, balance.scope, balance.period_unit
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balance_without_detail_says_so() {
        let balance = Historical {
            source: "legacy-gl",
            period_unit: "month",
            scope: "book-b",
            detail_available: false,
        };
        assert!(describe(&balance).contains("no detail"));
    }
}
