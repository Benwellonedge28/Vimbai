//! Validation: a candidate is valid when its source, policy and exact effects are all complete and in scope. Being valid
//! says nothing about whether it has been made durable.

#[derive(Clone, Debug, Default)]
pub struct Check {
    pub source_in_scope: bool,
    pub policy_pinned: bool,
    pub effects_exact: bool,
}

pub fn validate(check: &Check) -> Result<(), Vec<&'static str>> {
    let mut problems = Vec::new();
    if !check.source_in_scope {
        problems.push("the source is outside the scope");
    }
    if !check.policy_pinned {
        problems.push("no policy edition is pinned");
    }
    if !check.effects_exact {
        problems.push("an effect is not exact");
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_missing_part_is_named() {
        assert_eq!(validate(&Check::default()).unwrap_err().len(), 3);
        assert!(validate(&Check {
            source_in_scope: true,
            policy_pinned: true,
            effects_exact: true
        })
        .is_ok());
    }
}
