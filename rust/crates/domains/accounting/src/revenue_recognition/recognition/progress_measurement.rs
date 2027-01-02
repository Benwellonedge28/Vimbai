//! Measuring progress: the method, the denominator and the scope observed are pinned. Progress that is unsupported or
//! incomplete never defaults to fully satisfied.

use vimbai_common::Money;

pub fn progress(done: Option<&Money>, total: Option<&Money>) -> Result<Money, String> {
    match (done, total) {
        (Some(done), Some(total)) if !total.is_zero() => {
            let share = done.over(total);
            if Money::from_i64(1).minus(&share).is_negative() {
                Err("Progress above one hundred percent is not accepted.".into())
            } else {
                Ok(share)
            }
        }
        _ => Err("Progress cannot be measured; it is not assumed complete.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_progress_is_not_full() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            progress(Some(&money("30")), Some(&money("40"))).unwrap(),
            money("0.75")
        );
        assert!(progress(None, Some(&money("40"))).is_err());
        assert!(progress(Some(&money("50")), Some(&money("40"))).is_err());
    }
}
