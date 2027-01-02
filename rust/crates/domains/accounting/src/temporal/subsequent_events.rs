//! Events after the period: classified as adjusting or non-adjusting under dated, approved criteria. The source observation
//! is kept after the period closes.

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Adjusting,
    NonAdjusting,
    Unclassified,
}

pub fn classify(
    condition_existed_at_period_end: Option<bool>,
    criteria_edition: Option<&str>,
) -> Kind {
    match (condition_existed_at_period_end, criteria_edition) {
        (_, None) | (None, _) => Kind::Unclassified,
        (Some(true), Some(_)) => Kind::Adjusting,
        (Some(false), Some(_)) => Kind::NonAdjusting,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_at_the_period_end_adjust() {
        assert_eq!(classify(Some(true), Some("ias10-v1")), Kind::Adjusting);
        assert_eq!(classify(Some(false), Some("ias10-v1")), Kind::NonAdjusting);
        assert_eq!(classify(None, Some("ias10-v1")), Kind::Unclassified);
    }
}
