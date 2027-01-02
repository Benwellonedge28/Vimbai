//! A message in a language, with its values in their places.

use std::collections::BTreeMap;

use crate::formatting::monetary::format_amount;
use crate::formatting::numbers::{format_number, Places};
use crate::locales::{LocaleId, LocaleRegistry};
use crate::messages::{placeholders, Argument, MessageCatalogue};
use crate::InternationalisationError;

/// The words, the language they are in, and whether that is a fallback of the language asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    pub text: String,
    pub locale: LocaleId,
    pub fell_back: bool,
}

/// The message in the language asked, or in the nearest language it falls back to. A value the message needs and was not given is an
/// error: an amount is never shown as nothing or zero.
pub fn render(
    catalogue: &MessageCatalogue,
    registry: &LocaleRegistry,
    id: &str,
    locale: &LocaleId,
    arguments: &BTreeMap<String, Argument>,
) -> Result<Rendered, InternationalisationError> {
    let (pattern, used) = registry
        .fallbacks(locale)?
        .into_iter()
        .find_map(|one| {
            catalogue
                .pattern(id, &one.id)
                .map(|pattern| (pattern, one.id.clone()))
        })
        .ok_or_else(|| InternationalisationError::MissingMessage(id.to_owned()))?;
    let symbols = registry.numbers(locale)?;
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    for name in placeholders(pattern)? {
        let value =
            arguments
                .get(&name)
                .ok_or_else(|| InternationalisationError::MissingArgument {
                    message: id.to_owned(),
                    argument: name.clone(),
                })?;
        let written = match value {
            Argument::Text(text) => text.clone(),
            Argument::Number(figure) => format_number(figure, symbols, Places::Exact).text,
            Argument::Amount {
                amount,
                currency,
                places,
            } => format_amount(amount, currency, *places, symbols)?.text,
        };
        values.insert(name, written);
    }
    let mut text = String::new();
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                text.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                text.push('}');
            }
            '{' => {
                let name: String = chars.by_ref().take_while(|c| *c != '}').collect();
                text.push_str(&values[&name]);
            }
            other => text.push(other),
        }
    }
    Ok(Rendered {
        fell_back: &used != locale,
        locale: used,
        text,
    })
}
