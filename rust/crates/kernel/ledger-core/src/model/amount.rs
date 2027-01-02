//! An amount as the model holds it: Common's exact Money with its currency and basis, as `currency::amount_binding` binds them. There is
//! no second amount type.

pub use crate::currency::amount_binding::{Basis, BoundAmount};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::reference::CurrencyRef;
    use vimbai_common::Money;

    #[test]
    fn the_model_amount_is_the_bound_amount() {
        let one = BoundAmount {
            amount: Money::parse("1").unwrap(),
            currency: CurrencyRef::new("USD", 1).unwrap(),
            basis: Basis::Transaction,
        };
        assert_eq!(one.basis, Basis::Transaction);
    }
}
