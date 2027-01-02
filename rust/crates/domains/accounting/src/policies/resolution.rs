//! Resolving a policy: the approved edition in force, by a fixed precedence, or an answer that none applies or that two
//! conflict. When two active policies treat the same fact differently with no precedence declared, the answer is
//! ambiguity and no protected action is sent.

use super::Edition;

#[derive(Debug, PartialEq, Eq)]
pub enum Resolved<'a> {
    One(&'a Edition),
    Missing,
    Ambiguous(Vec<&'a Edition>),
}

pub fn resolve<'a>(editions: &'a [Edition], on: &str, precedence: &[&str]) -> Resolved<'a> {
    let live: Vec<&Edition> = editions
        .iter()
        .filter(|edition| edition.covers(on))
        .collect();
    if live.is_empty() {
        return Resolved::Missing;
    }
    for scope in precedence {
        let at: Vec<&Edition> = live
            .iter()
            .copied()
            .filter(|edition| edition.scope == *scope)
            .collect();
        match at.as_slice() {
            [] => continue,
            [one] => return Resolved::One(one),
            _ => return Resolved::Ambiguous(at),
        }
    }
    match live.as_slice() {
        [one] => Resolved::One(one),
        _ if live
            .iter()
            .all(|edition| edition.treatment == live[0].treatment) =>
        {
            Resolved::One(live[0])
        }
        _ => Resolved::Ambiguous(live),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edition(scope: &str, treatment: &str) -> Edition {
        Edition {
            policy: "rev".into(),
            edition: 1,
            scope: scope.into(),
            from: "2026-01-01".into(),
            until: None,
            treatment: treatment.into(),
        }
    }

    #[test]
    fn conflicting_policies_without_precedence_are_ambiguous() {
        let editions = vec![
            edition("org", "point in time"),
            edition("book-b", "over time"),
        ];
        assert!(matches!(
            resolve(&editions, "2027-01-15", &[]),
            Resolved::Ambiguous(_)
        ));
        assert_eq!(
            resolve(&editions, "2027-01-15", &["book-b", "org"]),
            Resolved::One(&editions[1])
        );
        assert_eq!(resolve(&editions, "2025-01-15", &[]), Resolved::Missing);
    }
}
