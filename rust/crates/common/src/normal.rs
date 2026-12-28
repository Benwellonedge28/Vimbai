//! One old name: a text field read the old way.
//!
//! The normal distribution that gave this module its name is `numeric::approximation`, which works in exact decimals to as many
//! places as it is asked for. Option prices are in the market risk calculator.

/// A string field out of a JSON payload, empty when it was never given.
///
/// This sat in the store's reader module, which is why a pure arithmetic crate ended up depending on the database
/// adapter to read one string out of a request. It is a payload helper, not storage, so it lives with the rest of the
/// shared vocabulary and the store delegates here rather than keeping a second copy.
pub fn payload_text(payload: &serde_json::Value, key: &str) -> String {
    payload
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string()
}
