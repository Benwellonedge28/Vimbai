//! Reading an amount that an old entry stored as a JSON number. The number's text is read exactly; if it carries more than six places the
//! loss is reported, never hidden, and the result is marked as coming from a legacy figure.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

#[derive(Debug, PartialEq, Eq)]
pub struct LegacyAmount {
    pub amount: Money,
    /// Places beyond six that the old figure carried and the ledger cannot keep.
    pub places_lost: usize,
}

pub fn from_legacy_number(number: &serde_json::Number) -> Result<LegacyAmount, LedgerError> {
    let text = number.to_string();
    if text.contains(['e', 'E']) {
        return Err(LedgerError::Unreadable {
            what: "an amount without an exponent",
            said: text,
        });
    }
    let places = text
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let places_lost = places.saturating_sub(6);
    let kept = if places_lost > 0 {
        &text[..text.len() - places_lost]
    } else {
        text.as_str()
    };
    let amount = Money::parse(kept).map_err(|_| LedgerError::Unreadable {
        what: "an amount",
        said: text.clone(),
    })?;
    Ok(LegacyAmount {
        amount,
        places_lost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> serde_json::Number {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn a_legacy_number_is_read_by_its_text_and_any_loss_is_reported() {
        assert_eq!(
            from_legacy_number(&number("12.5")).unwrap(),
            LegacyAmount {
                amount: Money::parse("12.5").unwrap(),
                places_lost: 0
            }
        );
        let long = from_legacy_number(&number("0.12345678")).unwrap();
        assert_eq!(long.places_lost, 2);
        assert_eq!(long.amount, Money::parse("0.123456").unwrap());
        assert!(from_legacy_number(&number("1e300")).is_err());
    }
}
