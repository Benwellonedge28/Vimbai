//! A number written with every digit, or rounded for show and said to be.

use crate::formatting::numbers::group;
use crate::locales::NumberSymbols;
use crate::Figure;

/// How many decimal places to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Places {
    /// Every digit as given.
    Exact,
    /// At least this many: zeros are added up to it, and zeros past it are left off. A digit that is not zero is never left off.
    AtLeast(u8),
    /// Rounded for show to this many, half away from zero. The figure is not changed, and the answer says when digits were dropped.
    Rounded(u8),
}

/// A number as text, and whether showing it dropped any digit that was not zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub text: String,
    pub dropped: bool,
}

pub fn format_number(figure: &Figure, symbols: &NumberSymbols, places: Places) -> Written {
    let (mut whole, mut fraction, mut dropped) = (
        figure.whole().to_owned(),
        figure.fraction().to_owned(),
        false,
    );
    match places {
        Places::Exact => {}
        Places::AtLeast(at_least) => {
            let at_least = usize::from(at_least);
            while fraction.len() > at_least && fraction.ends_with('0') {
                fraction.pop();
            }
            while fraction.len() < at_least {
                fraction.push('0');
            }
        }
        Places::Rounded(to) => {
            let to = usize::from(to);
            if fraction.len() > to {
                let cut = fraction[to..].to_owned();
                dropped = cut.chars().any(|c| c != '0');
                fraction.truncate(to);
                if cut.starts_with(|c: char| c >= '5') {
                    let mut digits: Vec<u8> = whole.bytes().chain(fraction.bytes()).collect();
                    let mut at = digits.len();
                    loop {
                        if at == 0 {
                            digits.insert(0, b'1');
                            break;
                        }
                        at -= 1;
                        if digits[at] == b'9' {
                            digits[at] = b'0';
                        } else {
                            digits[at] += 1;
                            break;
                        }
                    }
                    let split = digits.len() - fraction.len();
                    whole = String::from_utf8_lossy(&digits[..split]).into_owned();
                    fraction = String::from_utf8_lossy(&digits[split..]).into_owned();
                }
            }
            while fraction.len() < to {
                fraction.push('0');
            }
        }
    }
    let shown_zero = whole.chars().all(|c| c == '0') && fraction.chars().all(|c| c == '0');
    let mut text = String::new();
    if figure.is_negative() && !shown_zero {
        text.push(symbols.minus);
    }
    text.push_str(&group(&whole, symbols));
    if !fraction.is_empty() {
        text.push(symbols.decimal);
        text.push_str(&fraction);
    }
    Written { text, dropped }
}
