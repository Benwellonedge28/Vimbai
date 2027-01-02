//! The template registry: a Book profile resolves to a template and revision through configured entries. Different
//! profiles, such as a side hustle, a sole trader and a company, need not share a template.

use std::collections::BTreeMap;

pub fn resolve<'a>(
    entries: &'a BTreeMap<&str, (&str, u32)>,
    profile: &str,
) -> Result<&'a (&'a str, u32), String> {
    entries
        .get(profile)
        .ok_or_else(|| format!("No template is configured for {profile}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_resolve_through_configuration() {
        let entries = BTreeMap::from([
            ("hustle", ("commercial", 1)),
            ("company", ("commercial", 2)),
        ]);
        assert_eq!(resolve(&entries, "company").unwrap(), &("commercial", 2));
        assert_ne!(
            resolve(&entries, "hustle").unwrap(),
            resolve(&entries, "company").unwrap()
        );
        assert!(resolve(&entries, "cooperative").is_err());
    }
}
