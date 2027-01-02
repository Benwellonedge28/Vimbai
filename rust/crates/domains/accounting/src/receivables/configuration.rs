//! Receivables configuration: the ageing profile, its calendar and the allowed basis are pinned. An unknown profile never
//! picks some arbitrary set of periods.

use std::collections::BTreeMap;

pub fn profile<'a>(
    profiles: &'a BTreeMap<&str, Vec<i64>>,
    name: &str,
) -> Result<&'a [i64], String> {
    profiles
        .get(name)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("There is no ageing profile called {name}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_profile_is_refused() {
        let profiles = BTreeMap::from([("standard", vec![30, 60, 90])]);
        assert_eq!(profile(&profiles, "standard").unwrap(), &[30, 60, 90]);
        assert!(profile(&profiles, "weekly").is_err());
    }
}
