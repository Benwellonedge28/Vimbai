//! Amortisation schedules: when the useful life changes, only the future slices are rebuilt, from the remaining carrying
//! amount and the approved effective date.

use vimbai_common::Money;

pub fn rebuild(posted: &[Money], remaining_carrying: &Money, remaining_periods: u32) -> Vec<Money> {
    let mut slices = posted.to_vec();
    if remaining_periods > 0 {
        let each = remaining_carrying
            .over(&Money::from_i64(i64::from(remaining_periods)))
            .round_half_up(2);
        let mut left = remaining_carrying.clone();
        for index in 0..remaining_periods {
            let slice = if index + 1 == remaining_periods {
                left.clone()
            } else {
                each.clone()
            };
            left = left.minus(&slice);
            slices.push(slice);
        }
    }
    slices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posted_slices_are_kept_and_the_rest_rebuilt() {
        let money = |text: &str| Money::parse(text).unwrap();
        let slices = rebuild(&[money("10"), money("10")], &money("100"), 4);
        assert_eq!(slices.len(), 6);
        assert_eq!(slices[0], money("10"));
        assert_eq!(slices[2], money("25"));
    }
}
