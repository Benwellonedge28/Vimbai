//! Archiving an account removes it from new selection lists while its history can still be looked up and resolved.

pub struct Listed {
    pub id: String,
    pub archived: bool,
}

pub fn selectable(accounts: &[Listed]) -> Vec<&str> {
    accounts
        .iter()
        .filter(|account| !account.archived)
        .map(|account| account.id.as_str())
        .collect()
}

pub fn resolvable<'a>(accounts: &'a [Listed], id: &str) -> Option<&'a Listed> {
    accounts.iter().find(|account| account.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archived_account_is_hidden_but_resolvable() {
        let accounts = vec![
            Listed {
                id: "old".into(),
                archived: true,
            },
            Listed {
                id: "new".into(),
                archived: false,
            },
        ];
        assert_eq!(selectable(&accounts), vec!["new"]);
        assert!(resolvable(&accounts, "old").is_some());
    }
}
