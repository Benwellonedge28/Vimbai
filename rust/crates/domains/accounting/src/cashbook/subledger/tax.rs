//! Cash paid for tax: linked to the tax obligation it settles; a payment with no obligation is held unapplied.

pub fn settle(payment: &str, obligation: Option<&str>) -> Result<String, String> {
    obligation
        .map(|found| format!("{payment} settles {found}"))
        .ok_or_else(|| format!("{payment} has no tax obligation to settle; it is held unapplied."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tax_payment_settles_an_obligation() {
        assert!(settle("pay-9", Some("vat-2027-01")).is_ok());
        assert!(settle("pay-9", None).is_err());
    }
}
