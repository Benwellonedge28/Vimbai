//! The price of options and how it moves.
//!
//! The same service was carried over twice. The one that is kept is in `vimbai_market_risk`, and it answers here as well:
//! this copy worked out the loss of a day with the wrong point of the curve, and nothing used it.

pub use vimbai_market_risk::options::{
    price as price_options, pricing_from_json as from_json, Option,
    PricingRequest as OptionsPricingRequest, PricingResponse as OptionsPricingResult,
};
