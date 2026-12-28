//! Reading a number, strictly.

use crate::locales::{LocaleRegistry, NumberSymbols};
use crate::{Figure, InternationalisationError};

fn is_group(symbols: &NumberSymbols, c: char) -> bool {
    c == symbols.group || (symbols.group.is_whitespace() && c == ' ')
}

/// A number as the language writes it: an optional minus, whole digits with or without the language's group separator in its
/// right places, and an optional decimal part. Every character must be read; anything left over is an error, never ignored.
pub fn read_number(
    text: &str,
    symbols: &NumberSymbols,
) -> Result<Figure, InternationalisationError> {
    let refuse = || InternationalisationError::Unreadable {
        what: "a number in this language",
        said: text.to_owned(),
    };
    let trimmed = text.trim();
    let (negative, rest) = match trimmed.strip_prefix([symbols.minus, '-', '\u{2212}']) {
        Some(rest) => (true, rest),
        None => (false, trimmed),
    };
    let (whole, fraction) = match rest.split_once(symbols.decimal) {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (rest, None),
    };
    if let Some(fraction) = fraction {
        if fraction.is_empty() || !fraction.chars().all(|c| c.is_ascii_digit()) {
            return Err(refuse());
        }
    }
    if whole.is_empty() {
        return Err(refuse());
    }
    let groups: Vec<&str> = whole.split(|c| is_group(symbols, c)).collect();
    if groups
        .iter()
        .any(|one| one.is_empty() || !one.chars().all(|c| c.is_ascii_digit()))
    {
        return Err(refuse());
    }
    if groups.len() > 1 {
        let primary = usize::from(symbols.primary_group);
        let secondary = usize::from(symbols.secondary_group);
        let last = groups.len() - 1;
        let fits = groups.iter().enumerate().all(|(at, one)| match at {
            0 => {
                one.len()
                    <= if last == 1 {
                        secondary.max(primary)
                    } else {
                        secondary
                    }
            }
            at if at == last => one.len() == primary,
            _ => one.len() == secondary,
        });
        if !fits {
            return Err(refuse());
        }
    }
    Ok(Figure::of(
        negative,
        &groups.concat(),
        fraction.unwrap_or(""),
    ))
}

/// A number read without saying which language wrote it. It is an answer only when every language held reads it as the same
/// number; `1,234` is one thousand two hundred and thirty-four in English and one and a bit in French, so it is refused with both.
pub fn read_in_any(
    text: &str,
    registry: &LocaleRegistry,
) -> Result<Figure, InternationalisationError> {
    let mut readings: Vec<Figure> = Vec::new();
    for one in registry.locales() {
        let symbols = registry.numbers(&one.id)?;
        if let Ok(figure) = read_number(text, symbols) {
            if !readings.iter().any(|seen| seen.same_number(&figure)) {
                readings.push(figure);
            }
        }
    }
    match readings.len() {
        0 => Err(InternationalisationError::Unreadable {
            what: "a number in any language held",
            said: text.to_owned(),
        }),
        1 => Ok(readings.remove(0)),
        _ => Err(InternationalisationError::Ambiguous {
            said: text.to_owned(),
            readings: readings.iter().map(ToString::to_string).collect(),
        }),
    }
}
