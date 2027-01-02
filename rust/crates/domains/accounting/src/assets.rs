//! Accounting for long-term assets: recognition, capitalisation, components, depreciation and amortisation, impairment,
//! revaluation and disposal. The asset's condition, custody and use stay with the domains that own them; this module
//! holds only the accounting. Reaching the residual value stops the charge; it does not retire the asset.

pub mod amortisation;
pub mod capitalisation;
pub mod carrying_amount;
pub mod component_accounting;
pub mod depreciation;
pub mod disposal;
pub mod impairment;
pub mod recognition;
pub mod revaluation;
pub mod subsequent_expenditure;

#[cfg(test)]
mod tests {
    use super::depreciation::straight_line::schedule;
    use vimbai_common::Money;

    #[test]
    fn cost_120_residual_20_over_10_periods_is_10_each_then_nothing() {
        let money = |text: &str| Money::parse(text).unwrap();
        let charges = schedule(&money("120"), &money("20"), 10, 2);
        assert!(charges.iter().all(|charge| charge == &money("10")));
        assert_eq!(
            super::depreciation::residual_value::charge(&money("20"), &money("20"), &money("10")),
            Money::zero()
        );
    }
}
