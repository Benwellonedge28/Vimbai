//! Effective dates: the supported edition is chosen by its effective interval and the recording cut. Editions whose
//! intervals overlap without being resolved are refused.

use super::Edition;

pub fn overlapping(editions: &[Edition]) -> Vec<(u32, u32)> {
    let mut found = Vec::new();
    for (index, first) in editions.iter().enumerate() {
        for second in &editions[index + 1..] {
            if first.policy != second.policy || first.scope != second.scope {
                continue;
            }
            let first_ends_after = first
                .until
                .as_deref()
                .is_none_or(|until| second.from.as_str() < until);
            let second_ends_after = second
                .until
                .as_deref()
                .is_none_or(|until| first.from.as_str() < until);
            if first_ends_after && second_ends_after {
                found.push((first.edition, second.edition));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edition(edition: u32, from: &str, until: Option<&str>) -> Edition {
        Edition {
            policy: "rev".into(),
            edition,
            scope: "org".into(),
            from: from.into(),
            until: until.map(str::to_owned),
            treatment: "t".into(),
        }
    }

    #[test]
    fn overlapping_editions_are_found() {
        assert!(overlapping(&[
            edition(1, "2026-01-01", Some("2027-01-01")),
            edition(2, "2027-01-01", None)
        ])
        .is_empty());
        assert_eq!(
            overlapping(&[
                edition(1, "2026-01-01", None),
                edition(2, "2027-01-01", None)
            ]),
            vec![(1, 2)]
        );
    }
}
