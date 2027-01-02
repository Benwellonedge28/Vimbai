//! The posting intent contract: the Book, the original operation, the balanced lines and the evidence, as one versioned
//! message.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingIntent {
    pub version: u32,
    pub book: String,
    pub operation: String,
    pub lines: Vec<(String, Money)>,
    pub evidence: Vec<String>,
}

impl PostingIntent {
    pub fn balanced(&self) -> bool {
        !self.lines.is_empty()
            && self
                .lines
                .iter()
                .fold(Money::zero(), |sum, (_, amount)| sum.plus(amount))
                .is_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_intent_must_balance() {
        let money = |text: &str| Money::parse(text).unwrap();
        let intent = PostingIntent {
            version: 1,
            book: "book-b".into(),
            operation: "op-1".into(),
            lines: vec![
                ("receivable".into(), money("100")),
                ("revenue".into(), money("-100")),
            ],
            evidence: vec!["inv-1".into()],
        };
        assert!(intent.balanced());
        assert!(!PostingIntent {
            lines: vec![("receivable".into(), money("100"))],
            ..intent
        }
        .balanced());
    }
}
