//! The old paths are checked against their own recorded outputs, apart from the new rules. An old path that still gives its recorded
//! answer is compatible; that says nothing about whether the answer meets the new rules.

#[derive(Debug, PartialEq, Eq)]
pub struct Compatibility {
    pub replayed: usize,
    pub differed: Vec<String>,
}

pub fn replay(cases: &[(String, String, String)]) -> Compatibility {
    Compatibility {
        replayed: cases.len(),
        differed: cases
            .iter()
            .filter(|(_, recorded, now)| recorded != now)
            .map(|(name, _, _)| name.clone())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_old_answer_is_named() {
        let cases = vec![
            (
                "balanced".to_owned(),
                "valid".to_owned(),
                "valid".to_owned(),
            ),
            ("short".to_owned(), "invalid".to_owned(), "valid".to_owned()),
        ];
        assert_eq!(
            replay(&cases),
            Compatibility {
                replayed: 2,
                differed: vec!["short".into()]
            }
        );
    }
}
