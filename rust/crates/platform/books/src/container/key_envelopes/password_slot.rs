//! A slot opened with a password. Books records that the slot is a password slot and, separately, what the key owner
//! answered; it never sees, stores or checks the password.

use crate::contracts::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasswordSlot {
    pub owner_ref: String,
    pub edition: u32,
    pub owner_result: Outcome<String>,
}

pub fn opened(slot: &PasswordSlot) -> bool {
    slot.owner_result.is_qualified()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owners_answer_opens_it() {
        let slot = PasswordSlot {
            owner_ref: "security".into(),
            edition: 1,
            owner_result: Outcome::Unqualified("wrong".into()),
        };
        assert!(!opened(&slot));
    }
}
