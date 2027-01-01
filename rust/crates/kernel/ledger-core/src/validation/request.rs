//! A request to validate: the Book, what kind of posting it is, and the edition the caller expects the Book to be at. Leaving the edition
//! out is different from giving zero, and both are kept as given.

use crate::foundation::scope::LedgerScope;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostingKind {
    Ordinary,
    Reversal,
    Adjustment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationRequest {
    pub scope: LedgerScope,
    pub kind: PostingKind,
    pub expected_edition: Option<u64>,
}

impl ValidationRequest {
    pub fn to_json(&self) -> serde_json::Value {
        let mut out = serde_json::json!({ "book": self.scope.book.as_str(), "kind": format!("{:?}", self.kind) });
        if let Some(edition) = self.expected_edition {
            out["expected_edition"] = serde_json::json!(edition);
        }
        out
    }

    pub fn expected_from_json(value: &serde_json::Value) -> Option<u64> {
        value
            .get("expected_edition")
            .and_then(serde_json::Value::as_u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn an_edition_left_out_and_an_edition_of_zero_come_back_different() {
        let left_out = ValidationRequest {
            scope: scope("b"),
            kind: PostingKind::Ordinary,
            expected_edition: None,
        };
        let zero = ValidationRequest {
            expected_edition: Some(0),
            ..left_out.clone()
        };
        assert_eq!(
            ValidationRequest::expected_from_json(&left_out.to_json()),
            None
        );
        assert_eq!(
            ValidationRequest::expected_from_json(&zero.to_json()),
            Some(0)
        );
    }
}
