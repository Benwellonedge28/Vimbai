//! What can go wrong. No error carries an amount.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CurrencyError {
    UnknownCurrency(String),
    /// More than one currency fits, and none was chosen.
    AmbiguousCurrency(String),
    /// It exists, but is not money that a price may be stated in: a metal, a test code, "no currency".
    NotOrdinaryMoney(String),
    InvalidIdentifier(String),
    /// Two currencies claim the same identity, or the same code on the same day.
    IdentifierCollision(String),
    UnknownPrecision(String),
    InvalidDefinition(String),
    InvalidEffectivePeriod(String),
    InvalidRedenomination(String),
    InvalidDenomination(String),
    /// A newer list of currencies cannot be used.
    InvalidUpdate(String),
}

impl CurrencyError {
    /// The fixed code other programs read.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownCurrency(_) => "currency.unknown",
            Self::AmbiguousCurrency(_) => "currency.ambiguous",
            Self::NotOrdinaryMoney(_) => "currency.not_ordinary_money",
            Self::InvalidIdentifier(_) => "currency.invalid_identifier",
            Self::IdentifierCollision(_) => "currency.identifier_collision",
            Self::UnknownPrecision(_) => "currency.unknown_precision",
            Self::InvalidDefinition(_) => "currency.invalid_definition",
            Self::InvalidEffectivePeriod(_) => "currency.invalid_effective_period",
            Self::InvalidRedenomination(_) => "currency.invalid_redenomination",
            Self::InvalidDenomination(_) => "currency.invalid_denomination",
            Self::InvalidUpdate(_) => "currency.invalid_update",
        }
    }
}

impl fmt::Display for CurrencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCurrency(what) => write!(f, "{what} is not a currency known here"),
            Self::AmbiguousCurrency(what) => {
                write!(
                    f,
                    "{what} fits more than one currency; say which, or give a date"
                )
            }
            Self::NotOrdinaryMoney(what) => {
                write!(
                    f,
                    "{what} is a code for something other than ordinary money"
                )
            }
            Self::InvalidIdentifier(what) => write!(f, "{what} is not a well-formed identifier"),
            Self::IdentifierCollision(what) => {
                write!(f, "{what} already belongs to another currency")
            }
            Self::UnknownPrecision(what) => {
                write!(f, "how many decimal places {what} has is not known")
            }
            Self::InvalidDefinition(what) => write!(f, "the definition of {what} is not complete"),
            Self::InvalidEffectivePeriod(what) => {
                write!(f, "{what} ends before it begins")
            }
            Self::InvalidRedenomination(what) => {
                write!(f, "the change from {what} is not a valid one")
            }
            Self::InvalidDenomination(what) => write!(f, "{what} is not a valid note or coin"),
            Self::InvalidUpdate(why) => {
                write!(f, "the list of currencies cannot be used: {why}")
            }
        }
    }
}

impl std::error::Error for CurrencyError {}
