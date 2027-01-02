//! Before an old path is replaced, each effect it made is mapped to the new path's effect, in the same Book, and the two are shown to
//! behave the same on recorded cases. Until every case passes, the old path stays.

#[derive(Debug, PartialEq, Eq)]
pub struct Replacement {
    pub mapped: usize,
    pub unmapped: Vec<String>,
    pub cases_failed: Vec<String>,
}

impl Replacement {
    pub fn may_replace(&self) -> bool {
        self.unmapped.is_empty() && self.cases_failed.is_empty() && self.mapped > 0
    }
}

pub fn plan(
    effects: &[String],
    mapping: &[(String, String)],
    cases: &[(String, bool)],
) -> Replacement {
    let unmapped: Vec<String> = effects
        .iter()
        .filter(|one| !mapping.iter().any(|(old, _)| old == *one))
        .cloned()
        .collect();
    Replacement {
        mapped: effects.len() - unmapped.len(),
        unmapped,
        cases_failed: cases
            .iter()
            .filter(|(_, passed)| !passed)
            .map(|(name, _)| name.clone())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_unmapped_effect_or_failed_case_keeps_the_old_path() {
        let effects = vec!["e1".to_owned(), "e2".to_owned()];
        let mapping = vec![("e1".to_owned(), "n1".to_owned())];
        assert!(!plan(&effects, &mapping, &[]).may_replace());
        let all = vec![
            ("e1".to_owned(), "n1".to_owned()),
            ("e2".to_owned(), "n2".to_owned()),
        ];
        assert!(plan(&effects, &all, &[("reversal".into(), true)]).may_replace());
        assert!(!plan(&effects, &all, &[("reversal".into(), false)]).may_replace());
    }
}
