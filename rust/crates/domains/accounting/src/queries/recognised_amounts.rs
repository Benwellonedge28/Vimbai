//! Recognised amounts: the recognition decision, the grade of its durable posting and the evidence still required are
//! shown separately. A reference to an amount with no recognition receipt leaves recognition unknown.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Recognised {
    pub decided: Money,
    pub posting: Option<String>,
    pub evidence_required: Vec<String>,
}

pub fn recognised(decided: &Money, receipt: Option<&str>) -> Recognised {
    Recognised {
        decided: decided.clone(),
        posting: receipt.map(str::to_owned),
        evidence_required: if receipt.is_none() {
            vec!["recognition receipt".into()]
        } else {
            Vec::new()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_receipt_leaves_recognition_unknown() {
        let shown = recognised(&Money::parse("12").unwrap(), None);
        assert_eq!((shown.posting, shown.evidence_required.len()), (None, 1));
    }
}
