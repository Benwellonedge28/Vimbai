//! The cash basis: only an independently verified cash event reaches the cash-basis view. An unverified transfer, a
//! disputed payment or an accepted invoice is not cash.

use vimbai_common::dates;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    VerifiedCash,
    UnverifiedTransfer,
    DisputedPayment,
    AcceptedInvoice,
}

pub fn period(event: Event, on: &str) -> Option<String> {
    (event == Event::VerifiedCash)
        .then(|| dates::month_of(on))
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_verified_cash_counts() {
        assert_eq!(
            period(Event::VerifiedCash, "2027-02-10").as_deref(),
            Some("2027-02")
        );
        for other in [
            Event::UnverifiedTransfer,
            Event::DisputedPayment,
            Event::AcceptedInvoice,
        ] {
            assert_eq!(period(other, "2027-02-10"), None);
        }
    }
}
