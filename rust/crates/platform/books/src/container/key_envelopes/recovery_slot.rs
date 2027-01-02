//! A recovery slot, for getting a Book back when every other key is lost. It is opened only through the key owner's
//! recovery process and brings back data, not the roles anyone had.

use crate::contracts::Outcome;

pub fn recover(owner_result: &Outcome<String>) -> Option<&String> {
    owner_result.qualified()
}

pub fn restores_roles() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_brings_back_data_not_roles() {
        assert!(recover(&Outcome::Qualified("keyref:r".into())).is_some());
        assert!(!restores_roles());
    }
}
