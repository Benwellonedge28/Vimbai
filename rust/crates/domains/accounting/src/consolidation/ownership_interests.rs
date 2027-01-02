//! Ownership interests: from legal ownership evidence with its version. Owning part of a neighbouring Book gives no
//! permission to read it.

use vimbai_common::Money;

pub struct Interest {
    pub owner: String,
    pub owned: String,
    pub share: Money,
    pub version: u32,
}

pub fn may_read(_interest: &Interest) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_is_not_access() {
        assert!(!may_read(&Interest {
            owner: "parent".into(),
            owned: "sub".into(),
            share: Money::parse("1").unwrap(),
            version: 1
        }));
    }
}
