//! Specialised accounting families: agriculture, borrowing costs, employee benefits, financial instruments,
//! hyperinflation, leases and provisions. Each family is exposed only when an approved framework edition covers it and
//! its source evidence qualifies; an unsupported family is switched off explicitly, and one waiting on a decision says
//! so.

pub mod agriculture;
pub mod borrowing_costs;
pub mod employee_benefits;
pub mod financial_instruments;
pub mod hyperinflation;
pub mod leases;
pub mod provisions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Family {
    Enabled { edition: String },
    Unsupported,
    Pending(String),
}

/// Whether a family may run for a Book.
pub fn family(
    supported_by_build: bool,
    framework_decision: Option<&str>,
    source_evidence: bool,
) -> Family {
    if !supported_by_build {
        return Family::Unsupported;
    }
    match (framework_decision, source_evidence) {
        (None, _) => Family::Pending("no applicable framework decision".into()),
        (Some(_), false) => Family::Pending("no qualified source evidence".into()),
        (Some(edition), true) => Family::Enabled {
            edition: edition.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_family_without_a_framework_decision_waits() {
        assert_eq!(
            family(true, Some("ifrs-2026"), true),
            Family::Enabled {
                edition: "ifrs-2026".into()
            }
        );
        assert_eq!(
            family(true, None, true),
            Family::Pending("no applicable framework decision".into())
        );
        assert_eq!(family(false, Some("ifrs-2026"), true), Family::Unsupported);
    }
}
