//! Cash balances: observed cash and committed postings compared by currency. An unknown opening balance is not zero.

use vimbai_common::Money;

pub fn closing(opening: Option<&Money>, movements: &[Money]) -> Result<Money, String> {
    let opening =
        opening.ok_or("The opening balance is unknown, so the closing balance is too.")?;
    Ok(movements
        .iter()
        .fold(opening.clone(), |sum, movement| sum.plus(movement)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_opening_is_not_zero() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(closing(None, &[money("10")]).is_err());
        assert_eq!(
            closing(Some(&Money::zero()), &[money("10")]).unwrap(),
            money("10")
        );
    }
}
