//! Disclosure requirements go to the statement coordinator with their evidence. That a requirement exists does not mean
//! the disclosure is complete.

pub struct Requirement {
    pub id: String,
    pub evidence: Vec<String>,
    pub drafted: bool,
}

pub fn incomplete(requirements: &[Requirement]) -> Vec<&str> {
    requirements
        .iter()
        .filter(|requirement| !requirement.drafted || requirement.evidence.is_empty())
        .map(|requirement| requirement.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_requirement_is_not_a_finished_disclosure() {
        let requirements = vec![
            Requirement {
                id: "leases".into(),
                evidence: vec!["lease-1".into()],
                drafted: true,
            },
            Requirement {
                id: "related".into(),
                evidence: vec![],
                drafted: false,
            },
        ];
        assert_eq!(incomplete(&requirements), vec!["related"]);
    }
}
