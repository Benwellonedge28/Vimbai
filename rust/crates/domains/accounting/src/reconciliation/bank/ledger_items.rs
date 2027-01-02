//! Ledger items: the posted effects on one cash account, for one Book, currency and date range, each keeping its journal
//! line id.

pub struct Effect {
    pub book: String,
    pub account: String,
    pub currency: String,
    pub on: String,
    pub line: String,
}

pub fn select<'a>(
    effects: &'a [Effect],
    book: &str,
    account: &str,
    currency: &str,
    from: &str,
    to: &str,
) -> Vec<&'a str> {
    effects
        .iter()
        .filter(|effect| {
            effect.book == book
                && effect.account == account
                && effect.currency == currency
                && effect.on.as_str() >= from
                && effect.on.as_str() <= to
        })
        .map(|effect| effect.line.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_account_currency_and_range() {
        let effects = vec![
            Effect {
                book: "b".into(),
                account: "bank".into(),
                currency: "USD".into(),
                on: "2027-01-10".into(),
                line: "je-1/2".into(),
            },
            Effect {
                book: "b".into(),
                account: "bank".into(),
                currency: "ZWG".into(),
                on: "2027-01-10".into(),
                line: "je-2/1".into(),
            },
        ];
        assert_eq!(
            select(&effects, "b", "bank", "USD", "2027-01-01", "2027-01-31"),
            vec!["je-1/2"]
        );
    }
}
