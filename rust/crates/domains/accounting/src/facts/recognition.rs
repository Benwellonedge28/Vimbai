//! Recognition: when and how a fact is recognised, chosen from the conditions its owner supports. Cash moving, or a
//! document being called an invoice, does not settle it.

use super::business_fact::BusinessFact;

/// The conditions a treatment asks for, each met only by evidence the fact carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conditions {
    pub treatment: String,
    pub required_evidence: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recognition {
    On { date: String, treatment: String },
    NotYet { missing: Vec<String> },
}

/// Recognise on the fact's effective date when every condition's evidence is present; otherwise say what is missing.
pub fn recognise(fact: &BusinessFact, conditions: &Conditions) -> Recognition {
    let missing: Vec<String> = conditions
        .required_evidence
        .iter()
        .filter(|kind| {
            !fact
                .evidence
                .iter()
                .any(|held| held.starts_with(kind.as_str()))
        })
        .cloned()
        .collect();
    if missing.is_empty() {
        Recognition::On {
            date: fact.effective_on.clone(),
            treatment: conditions.treatment.clone(),
        }
    } else {
        Recognition::NotYet { missing }
    }
}

#[cfg(test)]
mod tests {
    use super::super::business_fact::sample;
    use super::super::types::FactKind;
    use super::*;

    #[test]
    fn a_cash_receipt_alone_does_not_recognise_revenue() {
        let mut fact = sample(FactKind::Sale);
        fact.evidence = vec!["cash-1".into()];
        let conditions = Conditions {
            treatment: "revenue".into(),
            required_evidence: vec!["delivery".into()],
        };
        assert_eq!(
            recognise(&fact, &conditions),
            Recognition::NotYet {
                missing: vec!["delivery".into()]
            }
        );
        fact.evidence.push("delivery-9".into());
        assert_eq!(
            recognise(&fact, &conditions),
            Recognition::On {
                date: "2027-01-02".into(),
                treatment: "revenue".into()
            }
        );
    }
}
