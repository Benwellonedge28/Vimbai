//! The transaction currency: the original trade amount and its ISO code (or unit) are kept exactly, even when the
//! settlement happens in another currency.

use vimbai_common::{currencies, Money};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradeAmount {
    pub amount: Money,
    pub currency: String,
}

pub fn record(amount: &str, currency: &str) -> Result<TradeAmount, String> {
    currencies::currency(currency)?;
    Ok(TradeAmount {
        amount: Money::parse(amount).map_err(|error| error.to_string())?,
        currency: currency.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trade_amount_is_kept_exactly() {
        let trade = record("100.00", "EUR").unwrap();
        assert_eq!(trade.amount, Money::parse("100").unwrap());
        assert!(record("1", "EURO").is_err());
    }
}
