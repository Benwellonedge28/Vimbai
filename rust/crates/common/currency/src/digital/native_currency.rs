//! The own money of a few well-known networks.

use super::{digital_currency, DigitalKind, NetworkReference};
use crate::definition::CurrencyDefinition;
use crate::CurrencyError;

/// Network, code, name, decimal places.
const KNOWN: &[(&str, &str, &str, u8)] = &[
    ("bitcoin", "BTC", "Bitcoin", 8),
    ("bitcoin-cash", "BCH", "Bitcoin Cash", 8),
    ("ethereum", "ETH", "Ether", 18),
    ("litecoin", "LTC", "Litecoin", 8),
    ("solana", "SOL", "Solana", 9),
    ("xrp-ledger", "XRP", "XRP", 6),
];

/// The money of a network, when Vimbai knows it. `None` for any other; it is not guessed.
pub fn native_currency(
    network: &NetworkReference,
) -> Option<Result<CurrencyDefinition, CurrencyError>> {
    let known = KNOWN.iter().find(|known| known.0 == network.as_str());
    known.map(|&(_, code, name, places)| {
        digital_currency(&DigitalKind::Native(network.clone()), code, name, places)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_network_tells_the_places_of_its_money() {
        let native = |name: &str| native_currency(&NetworkReference::read(name).expect("a name"));
        for known in KNOWN {
            let one = native(known.0).expect("known").expect("a currency");
            assert_eq!(
                (one.code.as_str(), one.places()),
                (known.1, Ok(i64::from(known.3)))
            );
        }
        assert!(native("nowhere").is_none());
    }
}
