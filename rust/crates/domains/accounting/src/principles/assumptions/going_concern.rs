//! Going concern: the basis comes from a dated, approved determination and the uncertainties documented with it. No
//! adverse flag is not a determination, and an unknown basis blocks an unqualified statement.

#[derive(Debug, PartialEq, Eq)]
pub enum Basis {
    GoingConcern { uncertainties: Vec<String> },
    NotGoingConcern,
    Unknown,
}

pub struct Determination {
    pub approved_on: String,
    pub going_concern: bool,
    pub uncertainties: Vec<String>,
}

pub fn basis(determination: Option<&Determination>, no_adverse_flags: bool) -> Basis {
    let _ = no_adverse_flags;
    match determination {
        Some(found) if found.going_concern => Basis::GoingConcern {
            uncertainties: found.uncertainties.clone(),
        },
        Some(_) => Basis::NotGoingConcern,
        None => Basis::Unknown,
    }
}

pub fn may_issue_unqualified(basis: &Basis) -> bool {
    matches!(basis, Basis::GoingConcern { uncertainties } if uncertainties.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_not_a_determination() {
        assert_eq!(basis(None, true), Basis::Unknown);
        assert!(!may_issue_unqualified(&basis(None, true)));
        let approved = Determination {
            approved_on: "2027-01-15".into(),
            going_concern: true,
            uncertainties: vec![],
        };
        assert!(may_issue_unqualified(&basis(Some(&approved), false)));
    }
}
