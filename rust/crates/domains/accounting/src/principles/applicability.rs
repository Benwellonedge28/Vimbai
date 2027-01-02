//! Applicability: the principle set is chosen by exact purpose, Book, basis and effective date. If any selector is
//! unresolved there is no decision, only a request for configuration.

use super::registry::PrincipleRule;
use super::Qualification;

pub struct Selector<'a> {
    pub purpose: Option<&'a str>,
    pub book: Option<&'a str>,
    pub basis: Option<&'a str>,
    pub on: Option<&'a str>,
}

pub fn applicable<'a>(
    rules: &'a [PrincipleRule],
    selector: &Selector<'_>,
) -> Result<Vec<&'a PrincipleRule>, Qualification> {
    let mut missing = Vec::new();
    for (name, value) in [
        ("purpose", selector.purpose),
        ("book", selector.book),
        ("basis", selector.basis),
        ("date", selector.on),
    ] {
        if value.is_none() {
            missing.push(name.to_owned());
        }
    }
    if !missing.is_empty() {
        return Err(Qualification::PendingConfiguration(missing));
    }
    let (purpose, book, basis, on) = (
        selector.purpose.unwrap_or_default(),
        selector.book.unwrap_or_default(),
        selector.basis.unwrap_or_default(),
        selector.on.unwrap_or_default(),
    );
    Ok(rules
        .iter()
        .filter(|rule| {
            rule.purpose == purpose && rule.book == book && rule.basis == basis && rule.covers(on)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::super::registry::rule;
    use super::*;

    #[test]
    fn an_unresolved_selector_gives_no_decision() {
        let rules = vec![rule("a", 1)];
        let partial = Selector {
            purpose: Some("statutory"),
            book: Some("book-b"),
            basis: None,
            on: Some("2027-01-02"),
        };
        assert_eq!(
            applicable(&rules, &partial).unwrap_err(),
            Qualification::PendingConfiguration(vec!["basis".into()])
        );
        let full = Selector {
            basis: Some("accrual"),
            ..partial
        };
        assert_eq!(applicable(&rules, &full).unwrap().len(), 1);
        let early = Selector {
            on: Some("2025-06-01"),
            ..full
        };
        assert!(applicable(&rules, &early).unwrap().is_empty());
    }
}
