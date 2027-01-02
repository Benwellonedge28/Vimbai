//! Settling payroll: a disbursement verified on its own is applied to the right obligations in scope. A payment provider's
//! acknowledgement is not enough.

pub fn settled(
    disbursement_verified: bool,
    obligation_in_scope: bool,
    _provider_acknowledged: bool,
) -> bool {
    disbursement_verified && obligation_in_scope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_acknowledgement_is_not_a_payment() {
        assert!(!settled(false, true, true));
        assert!(settled(true, true, false));
    }
}
