//! The adjustment journal: an adjustment is its own candidate, linked to what it adjusts, under the policy in force. It is
//! posted only when the ledger core's receipt says so.

pub struct Adjustment {
    pub adjusts: String,
    pub receipt: Option<String>,
}

pub fn posted(adjustment: &Adjustment) -> bool {
    adjustment.receipt.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adjustment_is_posted_only_with_a_receipt() {
        assert!(!posted(&Adjustment {
            adjusts: "je-1".into(),
            receipt: None
        }));
        assert!(posted(&Adjustment {
            adjusts: "je-1".into(),
            receipt: Some("r".into())
        }));
    }
}
