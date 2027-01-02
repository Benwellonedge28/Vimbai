//! The answer to a suggestion: one fit, several to choose from, or none. The amount is carried as given; nothing is posted.

use crate::principles::suggestions::ambiguity::needs_a_choice;
use crate::principles::suggestions::candidate::{matching, Suggested};
use crate::principles::suggestions::explanation::explain;
use crate::principles::suggestions::request::SuggestionRequest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Suggestion {
    One { suggested: Suggested, why: String },
    Choose(Vec<Suggested>),
    Unmatched(String),
}

pub fn suggest(request: &SuggestionRequest) -> Suggestion {
    let found = matching(&request.words());
    if needs_a_choice(&found) {
        return Suggestion::Choose(found);
    }
    match found.into_iter().next() {
        Some(suggested) => Suggestion::One {
            why: explain(&suggested),
            suggested,
        },
        None => Suggestion::Unmatched(request.described.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_fit_several_fits_and_none_are_three_answers() {
        assert!(matches!(
            suggest(&SuggestionRequest::new("a sale to Acme", None)),
            Suggestion::One { .. }
        ));
        let both = suggest(&SuggestionRequest::new("purchase after a sale", None));
        assert!(matches!(both, Suggestion::Choose(ref found) if found.len() == 2));
        assert_eq!(
            suggest(&SuggestionRequest::new("a goat", None)),
            Suggestion::Unmatched("a goat".into())
        );
    }
}
