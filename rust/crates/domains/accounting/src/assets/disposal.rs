//! Disposal: physical retirement, accounting derecognition, proceeds and settlement are separate, and none stands in for
//! another's missing evidence. An asset retired in the yard stays on the register until derecognition is evidenced.

pub mod derecognition;
pub mod gain_or_loss;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct DisposalEvidence {
    pub physically_retired: bool,
    pub derecognition_receipt: Option<String>,
    pub proceeds_evidence: Option<String>,
}

pub fn on_register(evidence: &DisposalEvidence) -> bool {
    evidence.derecognition_receipt.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_retirement_alone_keeps_it_on_the_register() {
        assert!(on_register(&DisposalEvidence {
            physically_retired: true,
            ..DisposalEvidence::default()
        }));
        assert!(!on_register(&DisposalEvidence {
            derecognition_receipt: Some("J9".into()),
            ..DisposalEvidence::default()
        }));
    }
}
