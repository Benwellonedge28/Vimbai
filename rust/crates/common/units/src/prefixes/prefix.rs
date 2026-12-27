//! One prefix, and finding it at the start of a word.

use super::binary_prefix::BINARY;
use super::decimal_prefix::DECIMAL;

/// Which prefixes a unit takes. A dozen takes none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixPolicy {
    None,
    Decimal,
    DecimalAndBinary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefix {
    pub name: &'static str,
    pub symbol: &'static str,
    /// 10 or 2.
    pub base: u8,
    pub power: i16,
}

fn all() -> impl Iterator<Item = Prefix> {
    let of = |base: u8| {
        move |&(name, symbol, power): &(&'static str, &'static str, i16)| Prefix {
            name,
            symbol,
            base,
            power,
        }
    };
    DECIMAL.iter().map(of(10)).chain(BINARY.iter().map(of(2)))
}

impl Prefix {
    pub(crate) fn fits(self, policy: PrefixPolicy) -> bool {
        match policy {
            PrefixPolicy::None => false,
            PrefixPolicy::Decimal => self.base == 10,
            PrefixPolicy::DecimalAndBinary => true,
        }
    }
}

/// Every way to read the start of `text` as a prefix, by its sign or by its name, with what is left. `u` is taken for `µ`, which many
/// keyboards do not have.
pub(crate) fn split(text: &str, by_name: bool) -> Vec<(Prefix, &str)> {
    let mut found = Vec::new();
    for prefix in all() {
        let start = if by_name { prefix.name } else { prefix.symbol };
        let other = if by_name || start != "\u{b5}" {
            start
        } else {
            "u"
        };
        // the Greek letter looks the same as the sign and is another character
        for start in [start, other, if other == "u" { "\u{3bc}" } else { start }] {
            if let Some(rest) = text.strip_prefix(start).filter(|rest| !rest.is_empty()) {
                if !found.contains(&(prefix, rest)) {
                    found.push((prefix, rest));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_matter() {
        let one = |text| split(text, false).first().map(|(prefix, _)| prefix.name);
        assert_eq!(one("mW"), Some("milli"));
        assert_eq!(one("MW"), Some("mega"));
        assert_eq!(one("\u{b5}g"), Some("micro"));
        assert_eq!(one("\u{3bc}g"), Some("micro"));
        assert_eq!(one("ug"), Some("micro"));
        assert_eq!(one("m"), None);
    }

    #[test]
    fn a_word_can_start_with_two_prefixes() {
        let read = split("dag", false);
        let names: Vec<&str> = read.iter().map(|(prefix, _)| prefix.name).collect();
        assert_eq!(names, ["deca", "deci"]);
        assert_eq!(split("kilogram", true)[0].1, "gram");
    }
}
