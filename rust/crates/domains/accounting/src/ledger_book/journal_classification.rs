//! Journal classification: the journal a fact goes to comes from what was recognised and the policy, never from what a
//! vendor feed claims or a screen labels it.

pub fn classify(
    recognised_kind: Option<&str>,
    _feed_claim: &str,
    _screen_label: &str,
) -> Result<&'static str, String> {
    match recognised_kind {
        Some("sale") => Ok("sales"),
        Some("purchase") => Ok("purchases"),
        Some("receipt") => Ok("receipts"),
        Some("payment") => Ok("payments"),
        Some("return") => Ok("returns"),
        Some("adjustment") => Ok("adjustments"),
        Some(_) => Ok("general"),
        None => Err("Nothing has been recognised to classify.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feed_claim_does_not_decide() {
        assert_eq!(
            classify(Some("purchase"), "sale", "Sales").unwrap(),
            "purchases"
        );
        assert!(classify(None, "sale", "Sales").is_err());
    }
}
