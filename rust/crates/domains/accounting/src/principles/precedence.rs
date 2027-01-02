//! Precedence: among applicable rules, the approved order of authority decides, then priority. A tie that remains is a
//! conflict, never whichever rule was loaded last.

use super::registry::PrincipleRule;
use super::Qualification;

/// Authority rank by rule id (lower is stronger): statute before framework before entity policy.
pub fn choose<'a>(
    candidates: &[&'a PrincipleRule],
    authority: impl Fn(&str) -> u32,
) -> Result<&'a PrincipleRule, Qualification> {
    let mut ranked: Vec<&PrincipleRule> = candidates.to_vec();
    ranked.sort_by(|a, b| {
        (authority(&a.id), a.priority)
            .cmp(&(authority(&b.id), b.priority))
            .then(a.id.cmp(&b.id))
    });
    match ranked.as_slice() {
        [] => Err(Qualification::PendingConfiguration(vec![
            "an applicable rule".into(),
        ])),
        [only] => Ok(only),
        [first, second, ..]
            if (authority(&first.id), first.priority)
                == (authority(&second.id), second.priority) =>
        {
            let mut ids = vec![first.id.clone(), second.id.clone()];
            ids.sort();
            Err(Qualification::Conflict(ids))
        }
        [first, ..] => Ok(first),
    }
}

#[cfg(test)]
mod tests {
    use super::super::registry::rule;
    use super::*;

    #[test]
    fn a_tie_is_a_conflict_whatever_the_load_order() {
        let (a, b) = (rule("a", 1), rule("b", 1));
        let flat = |_: &str| 1;
        let forward = choose(&[&a, &b], flat).unwrap_err();
        let reverse = choose(&[&b, &a], flat).unwrap_err();
        assert_eq!(forward, reverse);
        assert_eq!(
            forward,
            Qualification::Conflict(vec!["a".into(), "b".into()])
        );
        let statute_first = |id: &str| if id == "b" { 0 } else { 1 };
        assert_eq!(choose(&[&a, &b], statute_first).unwrap().id, "b");
    }
}
