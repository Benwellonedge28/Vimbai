//! Cash paid for assets: the payment is linked to the asset's acquisition record; paying is not acquiring.

pub fn link(payment: &str, acquisition: Option<&str>) -> Result<(String, String), String> {
    acquisition
        .map(|asset| (payment.to_owned(), asset.to_owned()))
        .ok_or_else(|| "There is no acquisition record to link the payment to.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payment_needs_its_acquisition_record() {
        assert!(link("pay-1", Some("A1")).is_ok());
        assert!(link("pay-1", None).is_err());
    }
}
