//! Due accounting: obligations due by an explicit as-of date, on the policy's calendar. Listing them posts nothing.

pub fn due<'a>(obligations: &'a [(&str, &str)], as_of: &str) -> Vec<&'a str> {
    obligations
        .iter()
        .filter(|(_, due_on)| *due_on <= as_of)
        .map(|(id, _)| *id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_is_by_the_as_of_date() {
        assert_eq!(
            due(
                &[
                    ("accrue rent", "2027-01-31"),
                    ("accrue bonus", "2027-03-31")
                ],
                "2027-01-31"
            ),
            vec!["accrue rent"]
        );
    }
}
