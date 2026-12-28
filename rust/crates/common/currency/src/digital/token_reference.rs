//! A token: the contract that issues it, and the network that contract is on.

use std::fmt;

use super::NetworkReference;
use crate::CurrencyError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenReference {
    network: NetworkReference,
    contract: String,
}

impl TokenReference {
    /// An address that begins with `0x` is the same in capitals and small letters. Any other is kept as written.
    pub fn new(network: NetworkReference, contract: &str) -> Result<Self, CurrencyError> {
        let said = contract.trim();
        let wrong = || CurrencyError::InvalidIdentifier(format!("{contract:?}"));
        let hex = said.strip_prefix("0x").or_else(|| said.strip_prefix("0X"));
        let contract = match hex {
            Some(digits) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_hexdigit()) => {
                format!("0x{}", digits.to_ascii_lowercase())
            }
            Some(_) => return Err(wrong()),
            None => said.to_owned(),
        };
        let fits = (1..=47).contains(&contract.len())
            && contract
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
        if fits {
            Ok(Self { network, contract })
        } else {
            Err(wrong())
        }
    }

    pub fn network(&self) -> &NetworkReference {
        &self.network
    }

    pub fn contract(&self) -> &str {
        &self.contract
    }
}

impl fmt::Display for TokenReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.network, self.contract)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_the_same_in_capitals_where_the_network_says_so() {
        let token = |contract: &str| {
            let network = NetworkReference::read("Ethereum").expect("a network");
            TokenReference::new(network, contract)
        };
        assert_eq!(token("0xAbC1"), token("0xabc1"));
        assert_ne!(token("AbC1"), token("abc1"));
        for wrong in ["", "0x", "0xZZ", "a.b", "a b"] {
            assert!(token(wrong).is_err(), "{wrong}");
        }
        assert!(NetworkReference::read("bit coin").is_err());
    }
}
