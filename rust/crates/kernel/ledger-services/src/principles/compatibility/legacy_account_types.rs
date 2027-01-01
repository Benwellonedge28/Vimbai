//! Older spellings of account types and the token each stands for, as a list someone checked. A spelling not on it is not guessed.

const ALIASES: [(&str, &str); 4] = [
    ("Asset", "current_asset"),
    ("Liability", "current_liability"),
    ("Income", "revenue"),
    ("Expense", "indirect_expense"),
];

pub fn current_for(old: &str) -> Option<&'static str> {
    ALIASES
        .iter()
        .find(|(spelling, _)| *spelling == old)
        .map(|(_, token)| *token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listed_spelling_maps_and_an_unlisted_one_does_not() {
        assert_eq!(current_for("Income"), Some("revenue"));
        assert_eq!(current_for("income"), None);
    }
}
