//! What a suggestion is asked: the transaction in words and the amount, when one is given. Words that match nothing stay unmatched.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuggestionRequest {
    pub described: String,
    pub amount: Option<Money>,
}

impl SuggestionRequest {
    pub fn new(described: &str, amount: Option<Money>) -> Self {
        Self {
            described: described.trim().to_owned(),
            amount,
        }
    }

    pub fn words(&self) -> String {
        self.described.to_lowercase()
    }
}
