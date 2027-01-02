//! Disclosures assembled from evidence: accounting policies, commitments, contingencies, estimates, related parties and
//! events after the reporting date. Accounting supplies the content with its evidence; taxonomies, legal interpretation
//! and publishing stay with their owners.

pub mod accounting_policies;
pub mod commitments;
pub mod contingencies;
pub mod estimates;
pub mod related_parties;
pub mod subsequent_events;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disclosure {
    pub topic: String,
    pub text: String,
    pub evidence: Vec<String>,
}

pub fn assemble(parts: Vec<Disclosure>) -> Result<Vec<Disclosure>, String> {
    if let Some(bare) = parts.iter().find(|part| part.evidence.is_empty()) {
        return Err(format!("The {} disclosure has no evidence.", bare.topic));
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_disclosure_carries_evidence() {
        let good = Disclosure {
            topic: "leases".into(),
            text: "two leases".into(),
            evidence: vec!["lease-1".into()],
        };
        assert!(assemble(vec![good.clone()]).is_ok());
        assert!(assemble(vec![
            good,
            Disclosure {
                topic: "tax".into(),
                text: "".into(),
                evidence: vec![]
            }
        ])
        .is_err());
    }
}
