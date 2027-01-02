//! Reporting date alignment: a member whose reporting date or recording cut does not match is reported as such. The last
//! report received is not assumed to be current.

pub fn misaligned<'a>(group_date: &str, members: &[(&'a str, &str)]) -> Vec<&'a str> {
    members
        .iter()
        .filter(|(_, date)| *date != group_date)
        .map(|(member, _)| *member)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_member_report_is_named() {
        assert_eq!(
            misaligned("2027-01-31", &[("a", "2027-01-31"), ("b", "2026-12-31")]),
            vec!["b"]
        );
    }
}
