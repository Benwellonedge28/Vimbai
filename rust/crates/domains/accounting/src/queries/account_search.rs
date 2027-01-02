//! Searching accounts: by stable scoped chart id, with declared aliases. A matching label never makes an account eligible
//! for posting.

pub struct Account<'a> {
    pub id: &'a str,
    pub aliases: &'a [&'a str],
    pub label: &'a str,
    pub postable: bool,
}

pub fn search<'a>(accounts: &'a [Account<'a>], text: &str) -> Vec<(&'a str, bool)> {
    accounts
        .iter()
        .filter(|account| {
            account.id == text
                || account.aliases.contains(&text)
                || account.label.eq_ignore_ascii_case(text)
        })
        .map(|account| (account.id, account.postable))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_match_keeps_the_accounts_own_eligibility() {
        let accounts = [Account {
            id: "acc-10",
            aliases: &["bank"],
            label: "Main bank",
            postable: false,
        }];
        assert_eq!(search(&accounts, "bank"), vec![("acc-10", false)]);
        assert_eq!(search(&accounts, "main bank"), vec![("acc-10", false)]);
    }
}
