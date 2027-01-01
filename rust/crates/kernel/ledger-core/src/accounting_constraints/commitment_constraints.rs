//! A commitment, such as an order placed or a budget set aside, is its own kind of record. It is not an accrual and not a payment, and it
//! is never posted to the journal as one.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectClass {
    Journal,
    Commitment,
    Statistical,
}

/// Only journal effects are posted.
pub fn is_posted(class: EffectClass) -> bool {
    class == EffectClass::Journal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_commitment_or_a_statistic_is_never_posted_as_a_journal_entry() {
        assert!(is_posted(EffectClass::Journal));
        assert!(!is_posted(EffectClass::Commitment));
        assert!(!is_posted(EffectClass::Statistical));
    }
}
