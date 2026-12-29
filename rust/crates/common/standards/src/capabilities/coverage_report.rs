//! How many of a standard's requirements Vimbai has evidence for, and which are still open.

/// What is known of one requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Support {
    /// Supported, with the test or document that shows it.
    Evidenced(String),
    /// Nothing shows whether it is supported. This is never counted as a pass.
    Unverified,
    /// Known not to be supported, with why.
    Unsupported(String),
}

/// A count and the open requirements by name. It is complete only when every requirement is evidenced, and even then it is evidence of
/// what Vimbai supports, not a finding that a set of books complies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub evidenced: usize,
    pub total: usize,
    pub open: Vec<String>,
}

impl Coverage {
    pub fn complete(&self) -> bool {
        self.total > 0 && self.evidenced == self.total
    }
}

pub fn coverage(requirements: &[(&str, Support)]) -> Coverage {
    let evidenced = requirements
        .iter()
        .filter(|(_, support)| matches!(support, Support::Evidenced(_)))
        .count();
    let open = requirements
        .iter()
        .filter(|(_, support)| !matches!(support, Support::Evidenced(_)))
        .map(|(name, _)| (*name).to_owned())
        .collect();
    Coverage {
        evidenced,
        total: requirements.len(),
        open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_of_ten_requirements_is_not_complete_and_the_two_open_are_named() {
        let mut requirements: Vec<(&str, Support)> = (1..=8)
            .map(|_| ("mapped", Support::Evidenced("a test".to_owned())))
            .collect();
        requirements.push(("going concern note", Support::Unverified));
        requirements.push((
            "segment report",
            Support::Unsupported("no segments yet".to_owned()),
        ));
        let found = coverage(&requirements);
        assert_eq!((found.evidenced, found.total), (8, 10));
        assert!(!found.complete());
        assert_eq!(found.open, ["going concern note", "segment report"]);
        assert!(!coverage(&[]).complete());
    }
}
