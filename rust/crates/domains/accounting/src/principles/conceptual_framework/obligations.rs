//! Obligations: a present obligation is kept apart from a forecast intention, an uncertain estimate and a verified
//! settlement, and keeps who owes, who is owed and the evidence for each.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    pub obligor: String,
    pub beneficiary: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Standing {
    Present(Obligation),
    Intention,
    Estimate,
    Settled,
}

pub fn standing(
    present_evidence: Option<Obligation>,
    intention: bool,
    estimate_only: bool,
    settled: bool,
) -> Standing {
    if settled {
        return Standing::Settled;
    }
    match present_evidence {
        Some(obligation)
            if !obligation.obligor.is_empty() && !obligation.beneficiary.is_empty() =>
        {
            Standing::Present(obligation)
        }
        _ if estimate_only => Standing::Estimate,
        _ => {
            let _ = intention;
            Standing::Intention
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_intention_is_not_an_obligation() {
        assert_eq!(standing(None, true, false, false), Standing::Intention);
        assert_eq!(standing(None, false, true, false), Standing::Estimate);
        let owed = Obligation {
            obligor: "book-b".into(),
            beneficiary: "landlord".into(),
            evidence: vec!["lease-1".into()],
        };
        assert!(
            matches!(standing(Some(owed), false, false, false), Standing::Present(found) if found.beneficiary == "landlord")
        );
    }
}
