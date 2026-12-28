//! Separating the whole digits into groups.

use crate::locales::NumberSymbols;

/// The whole digits with the language's separator between groups, counted from the right.
pub(crate) fn group(whole: &str, symbols: &NumberSymbols) -> String {
    let primary = usize::from(symbols.primary_group);
    let secondary = usize::from(symbols.secondary_group);
    if whole.len() < primary + usize::from(symbols.minimum_grouping) {
        return whole.to_owned();
    }
    let digits: Vec<char> = whole.chars().collect();
    let mut groups: Vec<String> = Vec::new();
    let mut end = digits.len();
    let mut size = primary;
    while end > 0 {
        let start = end.saturating_sub(size);
        groups.push(digits[start..end].iter().collect());
        end = start;
        size = secondary;
    }
    groups.reverse();
    groups.join(&symbols.group.to_string())
}
