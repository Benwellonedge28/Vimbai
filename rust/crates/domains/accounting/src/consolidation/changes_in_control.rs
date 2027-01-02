//! Changes in control: recognised under the approved policy in force on the date, with the historic group scope and each
//! resulting adjustment edition kept.

pub struct ScopeHistory {
    pub entries: Vec<(String, Vec<String>)>,
}

impl ScopeHistory {
    pub fn change(&mut self, on: &str, members: Vec<String>) -> Result<(), String> {
        if self
            .entries
            .last()
            .is_some_and(|(last, _)| on <= last.as_str())
        {
            return Err("A change of control is dated after the last one.".into());
        }
        self.entries.push((on.to_owned(), members));
        Ok(())
    }

    pub fn members_on(&self, on: &str) -> Option<&Vec<String>> {
        self.entries
            .iter()
            .rev()
            .find(|(from, _)| from.as_str() <= on)
            .map(|(_, members)| members)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_historic_scope_is_kept() {
        let mut history = ScopeHistory {
            entries: vec![("2026-01-01".into(), vec!["a".into()])],
        };
        history
            .change("2027-01-15", vec!["a".into(), "b".into()])
            .unwrap();
        assert_eq!(history.members_on("2026-06-30").unwrap().len(), 1);
        assert_eq!(history.members_on("2027-01-31").unwrap().len(), 2);
        assert!(history.change("2026-12-31", vec![]).is_err());
    }
}
