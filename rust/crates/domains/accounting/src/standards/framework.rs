//! A framework edition: its identity, purpose, edition, effective scope, capabilities and the requirements it refers
//! to. Restrictions belong to an edition, never to a framework's display name.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edition {
    pub framework: String,
    pub edition: String,
    pub purpose: String,
    pub jurisdictions: Vec<String>,
    pub entity_classes: Vec<String>,
    pub from: String,
    pub until: Option<String>,
    pub approved: bool,
    pub content_hash: String,
    pub requirements: Vec<String>,
    pub capabilities: Vec<String>,
}

impl Edition {
    /// Inclusive start, exclusive end.
    pub fn in_force(&self, on: &str) -> bool {
        self.from.as_str() <= on && self.until.as_deref().is_none_or(|until| on < until)
    }

    pub fn covers(&self, jurisdiction: &str, entity_class: &str, purpose: &str, on: &str) -> bool {
        self.approved
            && self.purpose == purpose
            && self.jurisdictions.iter().any(|held| held == jurisdiction)
            && self.entity_classes.iter().any(|held| held == entity_class)
            && self.in_force(on)
    }
}

#[cfg(test)]
pub(crate) fn edition(framework: &str, edition: &str) -> Edition {
    Edition {
        framework: framework.into(),
        edition: edition.into(),
        purpose: "general".into(),
        jurisdictions: vec!["ZW".into(), "PT".into()],
        entity_classes: vec!["company".into()],
        from: "2026-01-01".into(),
        until: None,
        approved: true,
        content_hash: format!("hash-{framework}-{edition}"),
        requirements: vec!["req-1".into(), "req-2".into()],
        capabilities: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restrictions_belong_to_the_edition() {
        let current = edition("ifrs", "2026");
        assert!(current.covers("ZW", "company", "general", "2027-01-31"));
        assert!(!current.covers("ZW", "charity", "general", "2027-01-31"));
        let unapproved = Edition {
            approved: false,
            ..edition("ifrs", "2027")
        };
        assert!(!unapproved.covers("ZW", "company", "general", "2027-01-31"));
    }
}
