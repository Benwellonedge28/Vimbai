//! Due dates: from approved terms or an amendment the contract accepted. A candidate date with no accepted evidence does
//! not replace the original, and a legacy item with no evidence stays undated.

pub fn due<'a>(original: Option<&'a str>, amendment: Option<(&'a str, bool)>) -> Option<&'a str> {
    match amendment {
        Some((date, true)) => Some(date),
        _ => original,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unaccepted_amendment_is_ignored() {
        assert_eq!(
            due(Some("2027-01-10"), Some(("2027-01-15", false))),
            Some("2027-01-10")
        );
        assert_eq!(
            due(Some("2027-01-10"), Some(("2027-01-15", true))),
            Some("2027-01-15")
        );
        assert_eq!(due(None, None), None);
    }
}
