//! The monetary unit: the measurement unit, the transaction currency and the presentation currency are stated apart.
//! Comparing across currencies needs an authorised conversion snapshot, and switching currency never relabels amounts.

use vimbai_common::{currencies, Money};

pub struct Amount {
    pub value: Money,
    pub currency: String,
}

pub fn compare(a: &Amount, b: &Amount, snapshot_rate: Option<&Money>) -> Result<Money, String> {
    if a.currency == b.currency {
        return Ok(a.value.minus(&b.value));
    }
    let rate = snapshot_rate.ok_or_else(|| {
        format!(
            "Comparing {} with {} needs a conversion snapshot.",
            a.currency, b.currency
        )
    })?;
    let converted = currencies::converted(&b.currency, &a.currency, &b.value, rate)?;
    Ok(a.value.minus(&converted))
}

/// Presenting in another currency converts; it never changes the stored amount's currency label.
pub fn present(stored: &Amount, presentation: &str, rate: &Money) -> Result<Amount, String> {
    Ok(Amount {
        value: currencies::converted(&stored.currency, presentation, &stored.value, rate)?,
        currency: presentation.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currencies_are_not_compared_without_a_snapshot() {
        let usd = Amount {
            value: Money::parse("10").unwrap(),
            currency: "USD".into(),
        };
        let eur = Amount {
            value: Money::parse("10").unwrap(),
            currency: "EUR".into(),
        };
        assert!(compare(&usd, &eur, None).is_err());
        assert!(compare(&usd, &eur, Some(&Money::parse("1.1").unwrap())).is_ok());
        let shown = present(&usd, "EUR", &Money::parse("0.9").unwrap()).unwrap();
        assert_eq!(shown.currency, "EUR");
        assert_eq!(usd.currency, "USD");
    }
}
