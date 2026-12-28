//! The only place digits are dropped, always by a rule the caller names.

mod modes;
mod quantization;
mod residual;

pub use modes::RoundingMode;
pub use quantization::{quantize, round_to_digits, QuantizationPolicy, Quantized};
pub use residual::residual;
