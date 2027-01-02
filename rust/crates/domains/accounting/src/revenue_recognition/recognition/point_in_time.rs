//! Recognition at a point in time: needs a documented transfer of control and its exact date. An order or a shipping status
//! alone is not enough.

pub fn recognise_on(
    control_transfer_date: Option<&str>,
    _order_status: &str,
    _shipping_status: &str,
) -> Option<String> {
    control_transfer_date.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_is_not_transferred() {
        assert_eq!(recognise_on(None, "confirmed", "shipped"), None);
        assert_eq!(
            recognise_on(Some("2027-01-20"), "confirmed", "delivered").as_deref(),
            Some("2027-01-20")
        );
    }
}
