//! Policy defaults: only a published, approved fallback for the same scope and purpose is used. When there is no policy,
//! recognition is not quietly substituted.

pub fn fallback<'a>(
    defaults: &'a [(&str, &str, &str, bool)],
    scope: &str,
    purpose: &str,
) -> Option<&'a str> {
    defaults
        .iter()
        .find(|(held_scope, held_purpose, _, approved)| {
            *held_scope == scope && *held_purpose == purpose && *approved
        })
        .map(|(_, _, policy, _)| *policy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unapproved_default_is_not_used() {
        let defaults = [
            ("org", "revenue", "rev-default", false),
            ("org", "inventory", "fifo-default", true),
        ];
        assert_eq!(fallback(&defaults, "org", "revenue"), None);
        assert_eq!(
            fallback(&defaults, "org", "inventory"),
            Some("fifo-default")
        );
    }
}
