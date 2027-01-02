//! Withholding: amounts deducted, payable, remitted and confirmed by the authority are tracked as separate components.

use vimbai_common::Money;

#[derive(Debug, Default)]
pub struct Withholding {
    pub deducted: Money,
    pub remitted: Money,
    pub confirmed: Money,
}

impl Withholding {
    pub fn payable(&self) -> Money {
        self.deducted.minus(&self.remitted)
    }
    pub fn unconfirmed(&self) -> Money {
        self.remitted.minus(&self.confirmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_component_is_separate() {
        let money = |text: &str| Money::parse(text).unwrap();
        let withholding = Withholding {
            deducted: money("50"),
            remitted: money("30"),
            confirmed: money("20"),
        };
        assert_eq!(
            (withholding.payable(), withholding.unconfirmed()),
            (money("20"), money("10"))
        );
    }
}
