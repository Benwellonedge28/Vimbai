//! Member-to-group chart mappings, versioned by scope. A member account with no mapping blocks the consolidation it
//! affects; no mapping is invented.

pub fn group_account<'a>(
    mapping: &'a [(&str, u32, &str, &str)],
    member: &str,
    version: u32,
    account: &str,
) -> Result<&'a str, String> {
    mapping
        .iter()
        .find(|(held_member, held_version, held_account, _)| {
            *held_member == member && *held_version == version && *held_account == account
        })
        .map(|(_, _, _, group)| *group)
        .ok_or_else(|| {
            format!("{member} account {account} has no group mapping in version {version}.")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmapped_account_blocks() {
        let mapping = [("sub-b", 2, "acc-9", "group-cash")];
        assert_eq!(
            group_account(&mapping, "sub-b", 2, "acc-9").unwrap(),
            "group-cash"
        );
        assert!(group_account(&mapping, "sub-b", 1, "acc-9").is_err());
    }
}
