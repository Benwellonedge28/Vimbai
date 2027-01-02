//! Payments: an outflow is recognised from supported facts, apart from the provider submission, its success response or a
//! payment instruction on the account.

#[derive(Debug, PartialEq, Eq)]
pub enum Outflow {
    Recognised,
    InstructedOnly,
    SubmittedOnly,
}

pub fn outflow(bank_debit_verified: bool, provider_success: bool, instruction: bool) -> Outflow {
    match (bank_debit_verified, provider_success, instruction) {
        (true, _, _) => Outflow::Recognised,
        (false, true, _) => Outflow::SubmittedOnly,
        _ => Outflow::InstructedOnly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_success_response_is_not_an_outflow() {
        assert_eq!(outflow(false, true, true), Outflow::SubmittedOnly);
        assert_eq!(outflow(true, false, false), Outflow::Recognised);
    }
}
