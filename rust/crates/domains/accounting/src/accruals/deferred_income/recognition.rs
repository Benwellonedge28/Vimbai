//! Recognising deferred income: qualifying consideration received before performance is credited to deferred income, not
//! revenue. The cash and billing evidence keep their own identities.

use vimbai_common::Money;

pub struct Deferred {
    pub obligation: String,
    pub amount: Money,
    pub cash_evidence: String,
}

pub fn defer(
    obligation: &str,
    received: &Money,
    performed: bool,
    cash_evidence: &str,
) -> Result<Deferred, String> {
    if performed {
        return Err("The work is done; this is revenue, not deferred income.".into());
    }
    Ok(Deferred {
        obligation: obligation.into(),
        amount: received.clone(),
        cash_evidence: cash_evidence.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_advance_is_deferred() {
        let deferred = defer("po-1", &Money::parse("900").unwrap(), false, "bank-7").unwrap();
        assert_eq!(deferred.cash_evidence, "bank-7");
        assert!(defer("po-1", &Money::parse("900").unwrap(), true, "bank-7").is_err());
    }
}
