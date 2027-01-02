//! Statement mappings: a source account and its classification in force are bound to defined statement lines. An account
//! allowed on an alternative presentation is not counted twice.

use std::collections::BTreeMap;

pub fn lines(mapping: &[(&str, &str, bool)]) -> Result<BTreeMap<String, String>, String> {
    let mut bound = BTreeMap::new();
    for (account, line, alternative) in mapping {
        if *alternative {
            continue;
        }
        if bound
            .insert((*account).to_owned(), (*line).to_owned())
            .is_some()
        {
            return Err(format!("{account} is bound to more than one primary line."));
        }
    }
    Ok(bound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_alternative_presentation_does_not_double_count() {
        let bound = lines(&[
            ("acc-1", "Revenue", false),
            ("acc-1", "Turnover (by nature)", true),
        ])
        .unwrap();
        assert_eq!(bound.len(), 1);
        assert!(lines(&[
            ("acc-1", "Revenue", false),
            ("acc-1", "Other income", false)
        ])
        .is_err());
    }
}
