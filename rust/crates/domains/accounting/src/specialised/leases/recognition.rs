//! Lease recognition: needs evidence that the lease has commenced and the policy that applies. Signing it, or paying the
//! first instalment, is not commencement.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Commencement {
    NotYet,
    Intent { basis: Money },
    Pending(String),
}

/// One commencement intent once commencement is qualified; it says nothing about payment.
pub fn commence(
    signed: bool,
    commencement_evidence: bool,
    approved_basis: Option<&Money>,
) -> Commencement {
    let _ = signed;
    match (commencement_evidence, approved_basis) {
        (false, _) => Commencement::NotYet,
        (true, None) => Commencement::Pending("the approved measurement basis".into()),
        (true, Some(basis)) => Commencement::Intent {
            basis: basis.clone(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_payment_is_not_commencement() {
        assert_eq!(
            commence(true, false, Some(&Money::parse("500").unwrap())),
            Commencement::NotYet
        );
        assert!(matches!(
            commence(true, true, None),
            Commencement::Pending(_)
        ));
    }
}
