//! Financial instruments: recognition, classification, measurement, impairment, derecognition and disclosures, composed
//! under the configured policy. Pricing, custody, settlement and regulatory classification stay with their owners; a
//! custody record or a price seen is not an accounting measurement.

pub mod classification;
pub mod derecognition;
pub mod disclosures;
pub mod impairment;
pub mod measurement;
pub mod recognition;

#[cfg(test)]
mod tests {
    use super::measurement::{measure, Measured};

    #[test]
    fn a_price_and_a_custody_record_are_not_a_measurement() {
        assert!(matches!(measure(None, Some("50")), Measured::Unresolved(_)));
    }
}
