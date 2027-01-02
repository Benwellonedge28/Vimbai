//! Requirements as data: each has an id, a kind, an effective interval and its evidence obligations. A mandatory rule
//! whose qualifying criteria are not stated is refused.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub id: String,
    pub kind: String,
    pub mandatory: bool,
    pub from: String,
    pub until: Option<String>,
    pub evidence_roles: Vec<String>,
    pub criteria: Option<String>,
}

pub fn admit(requirement: &Requirement) -> Result<(), String> {
    if requirement.mandatory
        && requirement
            .criteria
            .as_deref()
            .is_none_or(|criteria| criteria.trim().is_empty())
    {
        return Err(format!(
            "{} is mandatory but says nothing about what qualifies.",
            requirement.id
        ));
    }
    if requirement.evidence_roles.is_empty() {
        return Err(format!("{} names no evidence.", requirement.id));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn requirement(id: &str) -> Requirement {
    Requirement {
        id: id.into(),
        kind: "disclosure".into(),
        mandatory: true,
        from: "2026-01-01".into(),
        until: None,
        evidence_roles: vec!["note".into()],
        criteria: Some("a note is drafted and reviewed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mandatory_rule_needs_its_criteria() {
        assert!(admit(&requirement("r1")).is_ok());
        assert!(admit(&Requirement {
            criteria: None,
            ..requirement("r2")
        })
        .is_err());
        assert!(admit(&Requirement {
            criteria: None,
            mandatory: false,
            ..requirement("r3")
        })
        .is_ok());
    }
}
