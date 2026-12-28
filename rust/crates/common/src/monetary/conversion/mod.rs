//! Writing an amount in another form. An exchange rate is not a conversion here; that belongs to Currency.

mod exact;
mod loss_detection;
mod quantized;

pub use exact::{from_minor_units, to_minor_units};
pub use loss_detection::{losses, Losses, Target};
pub use quantized::{quantize_amount, QuantizedAmount};
