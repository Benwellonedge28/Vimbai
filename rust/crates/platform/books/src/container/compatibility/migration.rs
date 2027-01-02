//! Moving a container to the current format: the new container carries every segment of the old one with the same
//! bytes, and the old one is kept until the new one is checked.

use std::collections::BTreeMap;

pub fn carried_over(old: &BTreeMap<String, Vec<u8>>, new: &BTreeMap<String, Vec<u8>>) -> bool {
    old.iter().all(|(id, bytes)| new.get(id) == Some(bytes))
}

pub fn may_remove_old(carried: bool, new_checked: bool) -> bool {
    carried && new_checked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_container_stays_until_the_new_one_is_checked() {
        let old: BTreeMap<String, Vec<u8>> = [("ledger".to_string(), b"l".to_vec())].into();
        assert!(carried_over(&old, &old));
        assert!(!carried_over(&old, &BTreeMap::new()));
        assert!(!may_remove_old(true, false));
    }
}
