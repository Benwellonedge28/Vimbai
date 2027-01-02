//! Doubtful debts: the evidence and its review edition are classified. Nothing is written off automatically, and missing
//! data does not make a customer delinquent.

#[derive(Debug, PartialEq, Eq)]
pub enum Classification {
    Doubtful { review_edition: u32 },
    NotAssessed,
    Performing,
}

pub fn classify(evidence_of_doubt: Option<bool>, review_edition: u32) -> Classification {
    match evidence_of_doubt {
        Some(true) => Classification::Doubtful { review_edition },
        Some(false) => Classification::Performing,
        None => Classification::NotAssessed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_data_is_not_doubt() {
        assert_eq!(classify(None, 1), Classification::NotAssessed);
        assert_eq!(
            classify(Some(true), 3),
            Classification::Doubtful { review_edition: 3 }
        );
    }
}
