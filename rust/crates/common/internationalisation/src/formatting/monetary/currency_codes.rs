//! An amount with its currency's code, where the language puts it.

use crate::formatting::numbers::{format_number, Places, Written};
use crate::locales::{CodePlacement, NumberSymbols};
use crate::{Figure, InternationalisationError};

/// The amount with at least the currency's decimal places and every digit it has beyond them, and the currency's code before or
/// after it as the language writes it. The code is shown, never a symbol, because `$` names many currencies.
pub fn format_amount(
    amount: &Figure,
    currency: &str,
    currency_places: u8,
    symbols: &NumberSymbols,
) -> Result<Written, InternationalisationError> {
    if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(InternationalisationError::Unreadable {
            what: "a three-letter currency code like USD",
            said: currency.to_owned(),
        });
    }
    let number = format_number(amount, symbols, Places::AtLeast(currency_places));
    let text = match symbols.code {
        // a minus leads the whole amount, so the code is never read as the thing that is negative
        CodePlacement::Before => match number.text.strip_prefix(symbols.minus) {
            Some(rest) => format!("{}{currency}\u{00A0}{rest}", symbols.minus),
            None => format!("{currency}\u{00A0}{}", number.text),
        },
        CodePlacement::After => format!("{}\u{00A0}{currency}", number.text),
    };
    Ok(Written {
        text,
        dropped: number.dropped,
    })
}
