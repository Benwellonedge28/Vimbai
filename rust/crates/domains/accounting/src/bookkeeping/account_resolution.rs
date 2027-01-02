//! Resolving an account: the exact account role in the effective, scoped chart revision. An ambiguous mapping is refused
//! before any intent is built.

pub fn resolve<'a>(
    candidates: &[(&'a str, &str, u32)],
    role: &str,
    revision: u32,
) -> Result<&'a str, String> {
    let found: Vec<&str> = candidates
        .iter()
        .filter(|(_, held_role, held_revision)| *held_role == role && *held_revision == revision)
        .map(|(account, _, _)| *account)
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(format!(
            "No account plays the role {role} in chart revision {revision}."
        )),
        _ => Err(format!("More than one account plays the role {role}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ambiguous_role_is_refused() {
        let candidates = [
            ("acc-1", "receivable", 3),
            ("acc-2", "receivable", 3),
            ("acc-9", "revenue", 3),
        ];
        assert!(resolve(&candidates, "receivable", 3).is_err());
        assert_eq!(resolve(&candidates, "revenue", 3).unwrap(), "acc-9");
        assert!(resolve(&candidates, "revenue", 4).is_err());
    }
}
