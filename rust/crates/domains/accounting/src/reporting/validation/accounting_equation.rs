//! The accounting equation: assets equal liabilities plus equity, tested only when all three share scope and basis.
//! Whether a difference matters is a separate question from whether it exists.

use vimbai_common::Money;

use super::super::Cut;

pub fn test(
    cut_assets: &Cut,
    cut_liabilities: &Cut,
    cut_equity: &Cut,
    assets: &Money,
    liabilities: &Money,
    equity: &Money,
) -> Result<Money, String> {
    cut_assets.compatible(cut_liabilities)?;
    cut_assets.compatible(cut_equity)?;
    Ok(assets.minus(&liabilities.plus(equity)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_difference_is_exact_and_only_on_one_cut() {
        let cut = Cut::new("book-b", "2027-01-31");
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            test(
                &cut,
                &cut,
                &cut,
                &money("900"),
                &money("400"),
                &money("500")
            )
            .unwrap(),
            Money::zero()
        );
        assert_eq!(
            test(
                &cut,
                &cut,
                &cut,
                &money("900"),
                &money("400"),
                &money("499.99")
            )
            .unwrap(),
            money("0.01")
        );
        assert!(test(
            &cut,
            &Cut::new("book-b", "2027-02-28"),
            &cut,
            &money("1"),
            &money("1"),
            &money("0")
        )
        .is_err());
    }
}
