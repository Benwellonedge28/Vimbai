//! Payroll sub-ledger: approved payroll liabilities, adjustments and payments map to the same run's control effects. Only
//! totals by run are compared; no employee's pay is revealed.

use vimbai_common::Money;

pub fn run_difference(employee_lines: &[Money], control: &Money) -> Money {
    control.minus(
        &employee_lines
            .iter()
            .fold(Money::zero(), |sum, line| sum.plus(line)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_run_total_is_compared() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            run_difference(&[money("1000"), money("1200")], &money("2200")),
            Money::zero()
        );
    }
}
