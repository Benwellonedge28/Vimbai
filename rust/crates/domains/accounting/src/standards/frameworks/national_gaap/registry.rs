//! The national GAAP registry: source packages bound to jurisdiction codes, editions and what they supersede. An
//! ambiguous lookup is blocked.

pub struct Package {
    pub jurisdiction: String,
    pub edition: String,
    pub superseded_by: Option<String>,
}

pub fn lookup<'a>(packages: &'a [Package], jurisdiction: &str) -> Result<&'a Package, String> {
    let current: Vec<&Package> = packages
        .iter()
        .filter(|package| package.jurisdiction == jurisdiction && package.superseded_by.is_none())
        .collect();
    match current.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("No current package for {jurisdiction}.")),
        _ => Err(format!("More than one current package for {jurisdiction}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn superseded_packages_are_skipped_and_ambiguity_blocked() {
        let packages = vec![
            Package {
                jurisdiction: "PT".into(),
                edition: "2015".into(),
                superseded_by: Some("2026".into()),
            },
            Package {
                jurisdiction: "PT".into(),
                edition: "2026".into(),
                superseded_by: None,
            },
            Package {
                jurisdiction: "ES".into(),
                edition: "a".into(),
                superseded_by: None,
            },
            Package {
                jurisdiction: "ES".into(),
                edition: "b".into(),
                superseded_by: None,
            },
        ];
        assert_eq!(lookup(&packages, "PT").unwrap().edition, "2026");
        assert!(lookup(&packages, "ES").is_err());
    }
}
