//! A receipt is for one operation at one content. With no receipt the outcome is unknown: the caller reads before it sends again, and
//! never sends again just because no answer came.

use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundReceipt {
    pub operation: String,
    pub content: Digest,
    pub receipt: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Known {
    Committed(String),
    ForOtherContent,
    Unknown,
}

pub fn what_is_known(receipt: Option<&BoundReceipt>, operation: &str, content: &Digest) -> Known {
    match receipt {
        Some(one) if one.operation == operation && one.content == *content => {
            Known::Committed(one.receipt.clone())
        }
        Some(one) if one.operation == operation => Known::ForOtherContent,
        _ => Known::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn no_receipt_means_unknown_not_not_posted() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Transaction.code(),
            bytes: [byte; 32],
        };
        let receipt = BoundReceipt {
            operation: "op".into(),
            content: digest(1),
            receipt: "r-1".into(),
        };
        assert_eq!(what_is_known(None, "op", &digest(1)), Known::Unknown);
        assert_eq!(
            what_is_known(Some(&receipt), "op", &digest(1)),
            Known::Committed("r-1".into())
        );
        assert_eq!(
            what_is_known(Some(&receipt), "op", &digest(2)),
            Known::ForOtherContent
        );
    }
}
