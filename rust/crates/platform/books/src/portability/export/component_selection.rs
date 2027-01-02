//! Choosing which components to export, by their stable ids. Choosing none on purpose is different from not choosing:
//! the first exports nothing, the second exports everything the Book has.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    Unspecified,
    Explicit(Vec<String>),
}

pub fn chosen(selection: &Selection, available: &[&str]) -> Vec<String> {
    match selection {
        Selection::Unspecified => available.iter().map(|one| (*one).to_owned()).collect(),
        Selection::Explicit(ids) => ids
            .iter()
            .filter(|id| available.contains(&id.as_str()))
            .cloned()
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_choice_is_not_everything() {
        assert!(chosen(&Selection::Explicit(vec![]), &["ledger"]).is_empty());
        assert_eq!(chosen(&Selection::Unspecified, &["ledger"]), ["ledger"]);
    }
}
