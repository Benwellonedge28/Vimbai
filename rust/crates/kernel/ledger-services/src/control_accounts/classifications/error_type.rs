//! A break's kind, with the word it was first recorded under kept beside it when an older record is read.

use crate::control_accounts::classifications::catalogue::ERROR_TYPES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorType {
    pub registered: Option<&'static str>,
    pub recorded_as: String,
}

impl ErrorType {
    pub fn of(word: &str) -> Self {
        Self {
            registered: ERROR_TYPES.iter().find(|known| **known == word).copied(),
            recorded_as: word.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_word_keeps_its_own_spelling_and_is_not_guessed() {
        assert_eq!(
            ErrorType::of("posting_error").registered,
            Some("posting_error")
        );
        let old = ErrorType::of("posting_mistake");
        assert_eq!(old.registered, None);
        assert_eq!(old.recorded_as, "posting_mistake");
    }
}
