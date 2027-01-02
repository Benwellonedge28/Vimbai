//! Report scope: the entities asked for are kept apart from the ones actually observed. Anything withheld leaves the
//! report partial.

#[derive(Debug, PartialEq, Eq)]
pub enum Coverage {
    Full,
    Partial { withheld: Vec<String> },
}

pub fn coverage(requested: &[&str], observed: &[&str]) -> Coverage {
    let withheld: Vec<String> = requested
        .iter()
        .filter(|entity| !observed.contains(entity))
        .map(|entity| (*entity).to_owned())
        .collect();
    if withheld.is_empty() {
        Coverage::Full
    } else {
        Coverage::Partial { withheld }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withheld_entities_leave_the_report_partial() {
        assert_eq!(
            coverage(&["a", "b"], &["a"]),
            Coverage::Partial {
                withheld: vec!["b".into()]
            }
        );
        assert_eq!(coverage(&["a"], &["a", "z"]), Coverage::Full);
    }
}
