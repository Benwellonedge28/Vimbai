//! A revenue contract: bound to its owner's contract edition, scope and approved facts. Creating a contract earns nothing
//! and posts nothing; without an earned observation its price is only a draft label.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum PriceView {
    Draft(Money),
    Earned(Money),
}

pub fn view(price: &Money, earned: Option<&Money>) -> PriceView {
    match earned {
        Some(amount) => PriceView::Earned(amount.clone()),
        None => PriceView::Draft(price.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contract_alone_earns_nothing() {
        let price = Money::parse("100").unwrap();
        assert_eq!(view(&price, None), PriceView::Draft(price.clone()));
    }
}
