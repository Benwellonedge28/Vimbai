//! The commit observer: a posting moves to committed only on a qualified commit receipt whose digest and operation id
//! match. An acknowledgement is not enough.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Posting {
    Submitted { operation: String, digest: String },
    Committed { operation: String, receipt: String },
}

pub fn observe(
    posting: &Posting,
    receipt_operation: &str,
    receipt_digest: &str,
    receipt: &str,
    is_acknowledgement: bool,
) -> Result<Posting, String> {
    match posting {
        Posting::Submitted { operation, digest } => {
            if is_acknowledgement {
                return Err("An acknowledgement does not show the posting was committed.".into());
            }
            if operation != receipt_operation || digest != receipt_digest {
                return Err("The receipt is for a different operation or content.".into());
            }
            Ok(Posting::Committed {
                operation: operation.clone(),
                receipt: receipt.into(),
            })
        }
        Posting::Committed { .. } => Ok(posting.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_receipt_commits() {
        let submitted = Posting::Submitted {
            operation: "op-1".into(),
            digest: "d1".into(),
        };
        assert!(observe(&submitted, "op-1", "d1", "r1", true).is_err());
        assert!(observe(&submitted, "op-1", "d2", "r1", false).is_err());
        assert_eq!(
            observe(&submitted, "op-1", "d1", "r1", false).unwrap(),
            Posting::Committed {
                operation: "op-1".into(),
                receipt: "r1".into()
            }
        );
    }
}
