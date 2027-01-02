//! Profit centres: revenue and its costs are resolved through the mappings in force. Belonging to a profit centre gives
//! nobody access to anything.

use std::collections::BTreeMap;

pub fn centre<'a>(mappings: &'a BTreeMap<&str, &str>, account: &str) -> Option<&'a str> {
    mappings.get(account).copied()
}

pub fn may_read(granted: &[&str], centre: &str, _member_of_centre: bool) -> bool {
    granted.contains(&centre)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership_is_not_access() {
        let mappings = BTreeMap::from([("sales-north", "pc-north")]);
        assert_eq!(centre(&mappings, "sales-north"), Some("pc-north"));
        assert!(!may_read(&[], "pc-north", true));
    }
}
