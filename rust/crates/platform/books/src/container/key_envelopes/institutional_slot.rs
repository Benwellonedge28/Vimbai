//! A slot for an institution, such as the organisation that owns the Book. It keeps the institution, the policy
//! edition and the provider's result separately; being that institution does not open the package.

use crate::contracts::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstitutionalSlot {
    pub institution: String,
    pub policy_edition: u32,
    pub provider_result: Outcome<String>,
}

pub fn opens(slot: &InstitutionalSlot, _is_that_institution: bool) -> bool {
    slot.provider_result.is_qualified()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_alone_does_not_open() {
        let slot = InstitutionalSlot {
            institution: "coop".into(),
            policy_edition: 1,
            provider_result: Outcome::Unresolved("none".into()),
        };
        assert!(!opens(&slot, true));
    }
}
