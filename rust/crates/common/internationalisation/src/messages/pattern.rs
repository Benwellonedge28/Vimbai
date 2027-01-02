//! A message's words with the places where values go, written `{name}`.

use std::collections::BTreeSet;

use crate::{Figure, InternationalisationError};

/// A value to put in a message. An amount keeps its currency and every digit, and is written the way the language writes amounts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Argument {
    Text(String),
    Number(Figure),
    Amount {
        amount: Figure,
        currency: String,
        places: u8,
    },
}

/// The names of the places in a pattern, in order of first use. `{{` and `}}` write a brace. A brace left open or a place with no
/// name is an error, so a pattern that cannot be read is never shown half done.
pub fn placeholders(pattern: &str) -> Result<Vec<String>, InternationalisationError> {
    let refuse = || InternationalisationError::Unreadable {
        what: "a message with places written {name}",
        said: pattern.to_owned(),
    };
    let mut names: Vec<String> = Vec::new();
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '{' => {
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) if c.is_ascii_alphanumeric() || c == '_' => name.push(c),
                        _ => return Err(refuse()),
                    }
                }
                if name.is_empty() {
                    return Err(refuse());
                }
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            '}' => return Err(refuse()),
            _ => {}
        }
    }
    Ok(names)
}

pub(crate) fn same_places(one: &str, other: &str) -> Result<bool, InternationalisationError> {
    let one: BTreeSet<String> = placeholders(one)?.into_iter().collect();
    let other: BTreeSet<String> = placeholders(other)?.into_iter().collect();
    Ok(one == other)
}
