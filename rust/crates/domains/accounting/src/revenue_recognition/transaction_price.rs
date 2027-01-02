//! The transaction price: fixed, variable and explicitly excluded parts are kept apart, by approved version, before
//! allocation.

use vimbai_common::Money;

pub struct Price {
    pub version: u32,
    pub fixed: Money,
    pub variable_constrained: Money,
    pub excluded: Vec<(String, Money)>,
}

impl Price {
    pub fn to_allocate(&self) -> Money {
        self.fixed.plus(&self.variable_constrained)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excluded_amounts_stay_out() {
        let money = |text: &str| Money::parse(text).unwrap();
        let price = Price {
            version: 1,
            fixed: money("1000"),
            variable_constrained: money("150"),
            excluded: vec![("sales tax".into(), money("150"))],
        };
        assert_eq!(price.to_allocate(), money("1150"));
    }
}
