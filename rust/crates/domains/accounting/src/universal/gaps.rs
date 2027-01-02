//! The dependency gap protocol (DEPENDENCY-GAP-PROTOCOL): when a treatment needs something another owner provides and
//! it is not there yet, the gap is recorded with its owner, the contract expected, the treatments it blocks and the
//! evidence that will close it. No local stand-in is built. The blocked treatments say so; the others carry on.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub capability: String,
    pub owner: String,
    pub expected_contract: String,
    pub affected_treatments: Vec<String>,
    pub acceptance_evidence: String,
}

#[derive(Default)]
pub struct Gaps {
    open: BTreeMap<String, Gap>,
}

impl Gaps {
    pub fn record(&mut self, gap: Gap) -> Result<(), String> {
        if gap.owner.trim().is_empty() || gap.acceptance_evidence.trim().is_empty() {
            return Err("A gap names its owner and the evidence that will close it.".into());
        }
        self.open.insert(gap.capability.clone(), gap);
        Ok(())
    }

    /// Close a gap only with the evidence it asked for.
    pub fn close(&mut self, capability: &str, evidence: &str) -> Result<Gap, String> {
        match self.open.get(capability) {
            Some(gap) if gap.acceptance_evidence == evidence => {
                Ok(self.open.remove(capability).expect("present"))
            }
            Some(gap) => Err(format!(
                "{capability} closes on {}, not {evidence}.",
                gap.acceptance_evidence
            )),
            None => Err(format!("{capability} has no open gap.")),
        }
    }

    /// The open gap blocking a treatment, if any.
    pub fn blocking(&self, treatment: &str) -> Option<&Gap> {
        self.open.values().find(|gap| {
            gap.affected_treatments
                .iter()
                .any(|affected| affected == treatment)
        })
    }

    pub fn is_open(&self, capability: &str) -> bool {
        self.open.contains_key(capability)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gap() -> Gap {
        Gap {
            capability: "fair-value".into(),
            owner: "calculations".into(),
            expected_contract: "fair_value(asset, date) -> amount".into(),
            affected_treatments: vec!["revalue".into()],
            acceptance_evidence: "contract-test-17".into(),
        }
    }

    #[test]
    fn a_gap_blocks_only_its_treatments() {
        let mut gaps = Gaps::default();
        gaps.record(gap()).unwrap();
        assert!(gaps.blocking("revalue").is_some());
        assert!(gaps.blocking("sell").is_none());
    }

    #[test]
    fn a_gap_closes_on_its_evidence() {
        let mut gaps = Gaps::default();
        gaps.record(gap()).unwrap();
        assert!(gaps.close("fair-value", "trust me").is_err());
        gaps.close("fair-value", "contract-test-17").unwrap();
        assert!(!gaps.is_open("fair-value"));
        assert!(gaps
            .record(Gap {
                owner: "".into(),
                ..gap()
            })
            .is_err());
    }
}
