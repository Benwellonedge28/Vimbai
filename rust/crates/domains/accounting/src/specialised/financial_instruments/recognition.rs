//! Recognising a financial instrument: from the rights and obligations that qualify, on the approved initial date and
//! measurement. A row on a market watchlist is not a financial asset.

pub fn recognise(
    rights_or_obligations: bool,
    initial_date: Option<&str>,
    on_watchlist_only: bool,
) -> Result<String, String> {
    if on_watchlist_only || !rights_or_obligations {
        return Err("There are no contractual rights or obligations to recognise.".into());
    }
    initial_date
        .map(str::to_owned)
        .ok_or_else(|| "The initial recognition date has not been approved.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_watchlist_row_is_not_an_asset() {
        assert!(recognise(false, Some("2027-01-05"), true).is_err());
        assert_eq!(
            recognise(true, Some("2027-01-05"), false).unwrap(),
            "2027-01-05"
        );
    }
}
