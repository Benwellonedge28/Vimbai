//! Effective dates: each rule interval starts on its first day and ends before its last (inclusive start, exclusive
//! end). Early adoption needs explicit authority. Two active entries that overlap are refused unless an approved
//! precedence settles them.

pub struct Interval {
    pub id: String,
    pub from: String,
    pub until: Option<String>,
    pub early_adoption_from: Option<String>,
    pub early_adoption_authorised: bool,
}

pub fn effective_from(interval: &Interval) -> &str {
    match (
        &interval.early_adoption_from,
        interval.early_adoption_authorised,
    ) {
        (Some(early), true) => early,
        _ => &interval.from,
    }
}

pub fn overlap(a: &Interval, b: &Interval, approved_precedence: bool) -> Result<(), String> {
    let a_from = effective_from(a);
    let b_from = effective_from(b);
    let a_before_b_ends = b.until.as_deref().is_none_or(|until| a_from < until);
    let b_before_a_ends = a.until.as_deref().is_none_or(|until| b_from < until);
    if a_before_b_ends && b_before_a_ends && !approved_precedence {
        return Err(format!(
            "{} and {} are both active over the same days.",
            a.id, b.id
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interval(id: &str, from: &str, until: Option<&str>) -> Interval {
        Interval {
            id: id.into(),
            from: from.into(),
            until: until.map(str::to_owned),
            early_adoption_from: None,
            early_adoption_authorised: false,
        }
    }

    #[test]
    fn touching_intervals_do_not_overlap_and_early_adoption_needs_authority() {
        assert!(overlap(
            &interval("a", "2026-01-01", Some("2027-01-01")),
            &interval("b", "2027-01-01", None),
            false
        )
        .is_ok());
        assert!(overlap(
            &interval("a", "2026-01-01", Some("2027-06-01")),
            &interval("b", "2027-01-01", None),
            false
        )
        .is_err());
        let mut early = interval("c", "2028-01-01", None);
        early.early_adoption_from = Some("2027-01-01".into());
        assert_eq!(effective_from(&early), "2028-01-01");
        early.early_adoption_authorised = true;
        assert_eq!(effective_from(&early), "2027-01-01");
    }
}
