//! Values the caller may not see are replaced before anything is written to a log or an error.

pub fn redact(text: &str, hidden: &[&str]) -> String {
    hidden.iter().fold(text.to_owned(), |held, secret| {
        if secret.is_empty() {
            held
        } else {
            held.replace(secret, "[hidden]")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hidden_value_does_not_reach_the_log() {
        assert_eq!(
            redact("account 1234 refused for alice", &["1234"]),
            "account [hidden] refused for alice"
        );
    }
}
