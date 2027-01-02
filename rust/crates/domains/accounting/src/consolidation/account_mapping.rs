//! Group account mapping: each member account, by its exact identity and basis, maps to a group classification. An
//! unmapped account, or two mappings for one account, is refused.

use std::collections::BTreeMap;

pub fn map<'a>(
    mapping: &'a [(&str, &str, &str)],
    member_accounts: &[(&str, &str)],
) -> Result<BTreeMap<(String, String), &'a str>, String> {
    let mut mapped = BTreeMap::new();
    for (member, account) in member_accounts {
        let targets: Vec<&str> = mapping
            .iter()
            .filter(|(held_member, held_account, _)| {
                held_member == member && held_account == account
            })
            .map(|(_, _, group)| *group)
            .collect();
        match targets.as_slice() {
            [one] => {
                mapped.insert(((*member).to_owned(), (*account).to_owned()), *one);
            }
            [] => return Err(format!("{member} account {account} is not mapped.")),
            _ => {
                return Err(format!(
                    "{member} account {account} is mapped more than once."
                ))
            }
        }
    }
    Ok(mapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmapped_and_colliding_accounts_are_refused() {
        let mapping = [
            ("a", "cash-1", "cash"),
            ("b", "bank", "cash"),
            ("b", "bank", "investments"),
        ];
        assert!(map(&mapping, &[("a", "cash-1")]).is_ok());
        assert!(map(&mapping, &[("a", "petty")]).is_err());
        assert!(map(&mapping, &[("b", "bank")]).is_err());
    }
}
