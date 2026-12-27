//! A digital currency as a definition.

use super::{NetworkReference, TokenReference};
use crate::classification::CurrencyClass;
use crate::definition::{CurrencyDefinition, EffectivePeriod};
use crate::identity::{AlphabeticCode, CurrencyDefinitionId, CurrencyId, CurrencyNamespace};
use crate::precision::MinorUnits;
use crate::provenance::SourceReference;
use crate::CurrencyError;

/// What kind it is. A stablecoin follows another money and a wrapped one stands for it, but neither is that money and neither is worth
/// the same by definition: a rate is still needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DigitalKind {
    /// The network's own.
    Native(NetworkReference),
    Token(TokenReference),
    Stablecoin {
        token: TokenReference,
        follows: CurrencyId,
    },
    Wrapped {
        token: TokenReference,
        stands_for: CurrencyId,
    },
}

impl DigitalKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Native(_) => "native",
            Self::Token(_) => "token",
            Self::Stablecoin { .. } => "stablecoin",
            Self::Wrapped { .. } => "wrapped",
        }
    }

    /// `digital/bitcoin`, or `digital/ethereum.0x...` for a token. The code people write is not part of it.
    pub fn identity(&self) -> Result<CurrencyId, CurrencyError> {
        let key = match self {
            Self::Native(network) => network.to_string(),
            Self::Token(token) | Self::Stablecoin { token, .. } | Self::Wrapped { token, .. } => {
                token.to_string()
            }
        };
        CurrencyId::new(CurrencyNamespace::new(CurrencyNamespace::DIGITAL)?, &key)
    }
}

/// It has to say its name and its decimal places; neither is guessed.
pub fn digital_currency(
    kind: &DigitalKind,
    code: &str,
    name: &str,
    places: u8,
) -> Result<CurrencyDefinition, CurrencyError> {
    let definition = CurrencyDefinition {
        id: CurrencyDefinitionId::new(kind.identity()?, 1)?,
        code: AlphabeticCode::read(code)?,
        numeric: None,
        name: name.trim().to_owned(),
        class: CurrencyClass::Digital,
        minor_units: MinorUnits::Decimal(places),
        period: EffectivePeriod::NOT_RECORDED,
        source: SourceReference::new("stated by whoever registers it")?,
    };
    definition.check()?;
    Ok(definition)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{bundled, RegistryBuilder};

    fn dollar_token(network: &str) -> CurrencyDefinition {
        let network = NetworkReference::read(network).expect("a network");
        let kind = DigitalKind::Stablecoin {
            token: TokenReference::new(network, "0x01").expect("a token"),
            follows: CurrencyId::parse("iso4217/USD").expect("an identity"),
        };
        digital_currency(&kind, "USDX", "Dollar token", 6).expect("a currency")
    }

    #[test]
    fn one_code_on_two_networks_is_two_currencies() {
        let (one, other) = (dollar_token("ethereum"), dollar_token("polygon"));
        assert_eq!(one.code, other.code);
        assert_ne!(one.currency(), other.currency());
        // and neither is the dollar, or money without more being said
        assert!(!one.class.is_ordinary_money());
        let builder = RegistryBuilder::from_registry(bundled());
        let register = builder.currency(one).build().expect("a register");
        assert!(matches!(
            register.money("USDX"),
            Err(CurrencyError::NotOrdinaryMoney(_))
        ));
        assert_eq!(register.money("USD"), bundled().money("USD"));
    }
}
