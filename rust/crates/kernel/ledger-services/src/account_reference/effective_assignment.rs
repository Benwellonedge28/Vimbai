//! Which account a role belonged to on a day. Two assignments of one role that both hold on the same day are refused as overlapping
//! rather than one being picked.

use crate::account_resolution::role_reference::RoleAssignment;

pub fn on_day<'a>(
    assignments: &'a [RoleAssignment],
    role: &str,
    day: &str,
) -> Result<Option<&'a RoleAssignment>, String> {
    let holding: Vec<&RoleAssignment> = assignments
        .iter()
        .filter(|one| one.role == role && one.holds_on(Some(day)))
        .collect();
    match holding.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        many => Err(format!(
            "on {day} the role {role} is held by {}; an assignment has to end before the next begins",
            many.iter().map(|one| one.account.as_str()).collect::<Vec<_>>().join(" and ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(account: &str, from: Option<&str>, until: Option<&str>) -> RoleAssignment {
        RoleAssignment {
            role: "sales".into(),
            account: account.into(),
            chart_revision: 1,
            valid_from: from.map(str::to_owned),
            valid_until: until.map(str::to_owned),
        }
    }

    #[test]
    fn overlapping_assignments_are_refused_on_the_day_they_overlap() {
        let roles = [
            held("4000", None, Some("2026-06-30")),
            held("4100", Some("2026-06-15"), None),
        ];
        assert_eq!(
            on_day(&roles, "sales", "2026-03-01")
                .unwrap()
                .unwrap()
                .account,
            "4000"
        );
        assert!(on_day(&roles, "sales", "2026-06-20").is_err());
        assert_eq!(
            on_day(&roles, "sales", "2026-07-01")
                .unwrap()
                .unwrap()
                .account,
            "4100"
        );
    }
}
