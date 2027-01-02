//! Working capital components: classified amounts on one basis, with the working-capital assumptions stated. Estimates
//! without support are left out.

use vimbai_common::Money;

pub fn working_capital(
    current_assets: &[(Money, bool)],
    current_liabilities: &[(Money, bool)],
) -> (Money, usize) {
    let mut excluded = 0;
    let mut add = |rows: &[(Money, bool)]| {
        rows.iter().fold(Money::zero(), |sum, (amount, supported)| {
            if *supported {
                sum.plus(amount)
            } else {
                excluded += 1;
                sum
            }
        })
    };
    let assets = add(current_assets);
    let liabilities = add(current_liabilities);
    (assets.minus(&liabilities), excluded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_estimates_are_left_out_and_counted() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            working_capital(
                &[(money("500"), true), (money("50"), false)],
                &[(money("200"), true)]
            ),
            (money("300"), 1)
        );
    }
}
