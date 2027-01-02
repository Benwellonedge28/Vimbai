//! A report request: the periods, the entities chosen, the basis, the grade of output wanted and the disclosures the
//! requester is currently allowed to see, all declared up front.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Grade {
    Draft,
    Management,
    Statutory,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub periods: Vec<String>,
    pub entities: Vec<String>,
    pub basis: Option<String>,
    pub grade: Grade,
    pub permitted_disclosures: Vec<String>,
}

pub fn check(request: &Request) -> Result<(), Vec<&'static str>> {
    let mut missing = Vec::new();
    if request.periods.is_empty() {
        missing.push("periods");
    }
    if request.entities.is_empty() {
        missing.push("entities");
    }
    if request.basis.is_none() {
        missing.push("basis");
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_declares_everything() {
        let request = Request {
            periods: vec!["2027-01".into()],
            entities: vec!["book-b".into()],
            basis: None,
            grade: Grade::Management,
            permitted_disclosures: vec![],
        };
        assert_eq!(check(&request).unwrap_err(), vec!["basis"]);
        assert!(check(&Request {
            basis: Some("accrual".into()),
            ..request
        })
        .is_ok());
    }
}
