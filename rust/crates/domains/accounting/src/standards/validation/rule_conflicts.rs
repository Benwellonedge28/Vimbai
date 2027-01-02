//! Rule conflicts: overlapping applicable rules are reported, and nothing is chosen automatically until an approved
//! decision settles the overlap.

use super::Problem;

pub fn check(applicable: &[&str], approved_choice: Option<&str>) -> Result<String, Problem> {
    match (applicable, approved_choice) {
        ([only], _) => Ok((*only).to_owned()),
        (many, Some(choice)) if many.contains(&choice) => Ok(choice.to_owned()),
        ([], _) => Err(Problem::Incomplete(vec!["an applicable rule".into()])),
        (many, _) => Err(Problem::Contradictory(
            many.iter().map(|rule| (*rule).to_owned()).collect(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_overlap_waits_for_a_decision() {
        assert!(matches!(
            check(&["a", "b"], None),
            Err(Problem::Contradictory(_))
        ));
        assert_eq!(check(&["a", "b"], Some("b")).unwrap(), "b");
        assert!(check(&["a", "b"], Some("c")).is_err());
    }
}
