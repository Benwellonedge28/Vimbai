//! Posting eligibility: the account's status on the posting date, its scope, its purpose and whether it is a leaf. What
//! a screen happens to show is not the test.

pub struct Status {
    pub active_from: String,
    pub active_until: Option<String>,
    pub scope: String,
    pub leaf: bool,
}

pub fn eligible(
    status: &Status,
    posting_date: &str,
    scope: &str,
    _visible_on_screen: bool,
) -> Result<(), String> {
    if posting_date < status.active_from.as_str()
        || status
            .active_until
            .as_deref()
            .is_some_and(|until| posting_date >= until)
    {
        return Err("The account is not active on that date.".into());
    }
    if status.scope != scope {
        return Err("The account belongs to another scope.".into());
    }
    if !status.leaf {
        return Err("Post to a detail account, not a heading.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_or_inactive_account_refuses_postings() {
        let status = Status {
            active_from: "2026-01-01".into(),
            active_until: Some("2027-02-01".into()),
            scope: "book-b".into(),
            leaf: true,
        };
        assert!(eligible(&status, "2027-01-31", "book-b", false).is_ok());
        assert!(eligible(&status, "2027-02-01", "book-b", true).is_err());
        assert!(eligible(
            &Status {
                leaf: false,
                ..status
            },
            "2027-01-31",
            "book-b",
            true
        )
        .is_err());
    }
}
