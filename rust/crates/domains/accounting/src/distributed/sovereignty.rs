//! Data sovereignty (ACCOUNTING-DATA-SOVEREIGNTY): accounting reads only the scope it is permitted, and says plainly
//! what it could not see. A transfer of data the rules prohibit is blocked by the rule's owner, not worked around.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Residency {
    pub scope: String,
    pub region: String,
    /// Regions this scope's detail may be sent to.
    pub may_go_to: Vec<String>,
}

pub fn may_transfer(residency: &Residency, to_region: &str) -> Result<(), String> {
    if residency.region == to_region
        || residency
            .may_go_to
            .iter()
            .any(|allowed| allowed == to_region)
    {
        Ok(())
    } else {
        Err(format!(
            "{}'s detail may not leave {} for {to_region}.",
            residency.scope, residency.region
        ))
    }
}

/// Split requested scopes into those readable here and those that are disclosed as unavailable.
pub fn readable<'a>(requested: &[&'a Residency], here: &str) -> (Vec<&'a str>, Vec<&'a str>) {
    let mut allowed = Vec::new();
    let mut unavailable = Vec::new();
    for residency in requested {
        if may_transfer(residency, here).is_ok() {
            allowed.push(residency.scope.as_str());
        } else {
            unavailable.push(residency.scope.as_str());
        }
    }
    (allowed, unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prohibited_transfer_is_blocked_and_disclosed() {
        let eu = Residency {
            scope: "book-eu".into(),
            region: "eu".into(),
            may_go_to: vec![],
        };
        let zw = Residency {
            scope: "book-zw".into(),
            region: "zw".into(),
            may_go_to: vec!["eu".into()],
        };
        assert!(may_transfer(&eu, "zw").is_err());
        let (allowed, unavailable) = readable(&[&eu, &zw], "eu");
        assert_eq!(allowed, vec!["book-eu", "book-zw"]);
        assert!(unavailable.is_empty());
        let (_, unavailable) = readable(&[&eu, &zw], "zw");
        assert_eq!(unavailable, vec!["book-eu"]);
    }
}
