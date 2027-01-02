//! Allocating payroll cost: approved splits by cost centre and project, with the rounding residual placed by policy on the
//! last share.

use vimbai_common::Money;

pub fn split(
    cost: &Money,
    shares: &[(&str, Money)],
    places: i64,
) -> Result<Vec<(String, Money)>, String> {
    let total = shares
        .iter()
        .fold(Money::zero(), |sum, (_, share)| sum.plus(share));
    if total != Money::from_i64(1) {
        return Err("The approved splits do not add to one.".into());
    }
    let mut left = cost.clone();
    let mut out = Vec::new();
    for (index, (centre, share)) in shares.iter().enumerate() {
        let amount = if index + 1 == shares.len() {
            left.clone()
        } else {
            cost.times(share).round_half_up(places)
        };
        left = left.minus(&amount);
        out.push(((*centre).to_owned(), amount));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_add_back_to_the_cost() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = split(
            &money("100"),
            &[("cc-1", money("0.333")), ("cc-2", money("0.667"))],
            2,
        )
        .unwrap();
        assert_eq!(
            out,
            vec![
                ("cc-1".to_string(), money("33.3")),
                ("cc-2".to_string(), money("66.7"))
            ]
        );
        assert!(split(&money("100"), &[("cc-1", money("0.5"))], 2).is_err());
    }
}
