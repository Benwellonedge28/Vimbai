//! Liability recognition: tied to an effective obligation within the approved measurement scope. A payment that was
//! observed does not prove the liability it might have settled.

pub fn recognise(obligation_evidence: bool, payment_observed: bool) -> Result<(), String> {
    let _ = payment_observed;
    if obligation_evidence {
        Ok(())
    } else {
        Err("There is no evidence of the obligation itself.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payment_alone_does_not_make_a_liability() {
        assert!(recognise(false, true).is_err());
        assert!(recognise(true, false).is_ok());
    }
}
