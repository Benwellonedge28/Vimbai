//! Money that exists as entries on a network, and digital forms of official money. No wallets, keys or transfers.

mod cbdc;
mod digital_currency;
mod native_currency;
mod network_reference;
mod token_reference;

pub(crate) use cbdc::every_digital_form;
pub use cbdc::DigitalForm;
pub use digital_currency::{digital_currency, DigitalKind};
pub use native_currency::native_currency;
pub use network_reference::NetworkReference;
pub use token_reference::TokenReference;
