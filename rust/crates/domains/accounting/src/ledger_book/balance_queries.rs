//! Balance queries: opening, activity and closing over a compatible scope and the actual cut. A missing opening balance is
//! not read as zero.

use vimbai_common::Money;

pub fn closing(opening: Option<&Money>, activity: &[Money]) -> Option<Money> {
    opening.map(|opening| {
        activity
            .iter()
            .fold(opening.clone(), |sum, movement| sum.plus(movement))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_opening_means_no_closing() {
        assert_eq!(closing(None, &[Money::parse("5").unwrap()]), None);
        assert_eq!(
            closing(Some(&Money::zero()), &[Money::parse("5").unwrap()]),
            Some(Money::parse("5").unwrap())
        );
    }
}
