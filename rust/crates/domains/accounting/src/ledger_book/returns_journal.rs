//! The returns journal: accepting a return, verifying the refund and correcting the accounts are separate, and the original
//! sale stays linked.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Return {
    pub original_sale: String,
    pub accepted: bool,
    pub refund_verified: bool,
    pub correction: Option<String>,
}

pub fn complete(item: &Return) -> bool {
    item.accepted && item.refund_verified && item.correction.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_is_separate() {
        let accepted = Return {
            original_sale: "inv-3".into(),
            accepted: true,
            ..Return::default()
        };
        assert!(!complete(&accepted));
        assert!(complete(&Return {
            refund_verified: true,
            correction: Some("cn-1".into()),
            ..accepted
        }));
    }
}
