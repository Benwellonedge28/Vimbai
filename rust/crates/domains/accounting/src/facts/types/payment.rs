//! A payment: what a provider observed, whether it was verified, and how it was allocated, each kept apart. A provider's
//! report never makes the business the holder of the money.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payment {
    pub observed_by_provider: bool,
    pub verified: bool,
    pub allocated_to: Vec<String>,
}

impl Payment {
    pub fn settles(&self) -> bool {
        self.verified && !self.allocated_to.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_observed_but_unverified_payment_settles_nothing() {
        let payment = Payment {
            observed_by_provider: true,
            verified: false,
            allocated_to: vec!["invoice-1".into()],
        };
        assert!(!payment.settles());
        assert!(Payment {
            verified: true,
            ..payment
        }
        .settles());
    }
}
