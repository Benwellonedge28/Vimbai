//! Dimensions and limits (UNIVERSAL-DIMENSIONS-AND-LIMITS): dimensions are open identifiers with versioned
//! hierarchies from their owner. Tags are checked against them, and a total never counts the same amount twice by
//! adding a member and its parent. Work is paged within a budget the caller sets; the engine fixes no business limit of
//! its own, though physical and security limits still hold.

use std::collections::BTreeMap;

use vimbai_common::Money;

/// A dimension's hierarchy at one version: member to parent.
#[derive(Clone, Debug)]
pub struct Hierarchy {
    pub dimension: String,
    pub version: String,
    pub parents: BTreeMap<String, Option<String>>,
}

impl Hierarchy {
    pub fn contains(&self, member: &str) -> bool {
        self.parents.contains_key(member)
    }

    fn ancestors(&self, member: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut current = self.parents.get(member).cloned().flatten();
        while let Some(parent) = current {
            if found.contains(&parent) {
                break;
            }
            current = self.parents.get(&parent).cloned().flatten();
            found.push(parent);
        }
        found
    }

    /// Refuse a selection that holds a member together with one of its ancestors.
    pub fn check_no_overlap(&self, selection: &[&str]) -> Result<(), String> {
        for member in selection {
            if !self.contains(member) {
                return Err(format!(
                    "{member} is not in {} version {}.",
                    self.dimension, self.version
                ));
            }
            for ancestor in self.ancestors(member) {
                if selection.contains(&ancestor.as_str()) {
                    return Err(format!(
                        "{member} is already inside {ancestor}; adding both counts it twice."
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Sum amounts tagged by member over a selection that does not overlap.
pub fn total(
    hierarchy: &Hierarchy,
    amounts: &[(&str, Money)],
    selection: &[&str],
) -> Result<Money, String> {
    hierarchy.check_no_overlap(selection)?;
    let mut sum = Money::zero();
    for (member, amount) in amounts {
        let inside = selection.iter().any(|chosen| {
            chosen == member
                || hierarchy
                    .ancestors(member)
                    .iter()
                    .any(|ancestor| ancestor == chosen)
        });
        if inside {
            sum = sum.plus(amount);
        }
    }
    Ok(sum)
}

/// A page of work and where the next starts.
#[derive(Debug, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<usize>,
}

/// Take at most `budget` items from `start`. A zero budget is refused rather than looping for ever.
pub fn page<T: Clone>(items: &[T], start: usize, budget: usize) -> Result<Page<T>, String> {
    if budget == 0 {
        return Err("A page needs a budget of at least one item.".into());
    }
    let end = (start + budget).min(items.len());
    let slice = items.get(start..end).unwrap_or_default().to_vec();
    Ok(Page {
        items: slice,
        next: (end < items.len()).then_some(end),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regions() -> Hierarchy {
        Hierarchy {
            dimension: "region".into(),
            version: "v3".into(),
            parents: BTreeMap::from([
                ("world".into(), None),
                ("africa".into(), Some("world".into())),
                ("harare".into(), Some("africa".into())),
                ("lisbon".into(), Some("world".into())),
            ]),
        }
    }

    #[test]
    fn a_member_and_its_parent_are_not_added_twice() {
        let amounts = [
            ("harare", Money::parse("10").unwrap()),
            ("lisbon", Money::parse("5").unwrap()),
        ];
        assert!(total(&regions(), &amounts, &["africa", "harare"]).is_err());
        assert_eq!(
            total(&regions(), &amounts, &["africa", "lisbon"]).unwrap(),
            Money::parse("15").unwrap()
        );
        assert_eq!(
            total(&regions(), &amounts, &["world"]).unwrap(),
            Money::parse("15").unwrap()
        );
        assert!(total(&regions(), &amounts, &["mars"]).is_err());
    }

    #[test]
    fn paging_follows_the_budget() {
        let items: Vec<u32> = (0..5).collect();
        assert_eq!(
            page(&items, 0, 2).unwrap(),
            Page {
                items: vec![0, 1],
                next: Some(2)
            }
        );
        assert_eq!(
            page(&items, 4, 2).unwrap(),
            Page {
                items: vec![4],
                next: None
            }
        );
        assert!(page(&items, 0, 0).is_err());
    }
}
