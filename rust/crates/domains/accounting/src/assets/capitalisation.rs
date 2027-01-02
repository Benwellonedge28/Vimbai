//! Capitalisation: directly attributable costs above the approved threshold are capitalised; ineligible spending on the
//! same invoice is split out rather than capitalising the whole invoice.

use vimbai_common::Money;

pub struct Line {
    pub description: String,
    pub amount: Money,
    pub directly_attributable: bool,
}

pub fn split(lines: &[Line], threshold: &Money) -> (Money, Money) {
    let eligible = lines
        .iter()
        .filter(|line| line.directly_attributable)
        .fold(Money::zero(), |sum, line| sum.plus(&line.amount));
    let total = lines
        .iter()
        .fold(Money::zero(), |sum, line| sum.plus(&line.amount));
    if eligible.minus(threshold).is_negative() {
        (Money::zero(), total)
    } else {
        (eligible.clone(), total.minus(&eligible))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_invoice_is_split() {
        let money = |text: &str| Money::parse(text).unwrap();
        let lines = vec![
            Line {
                description: "machine".into(),
                amount: money("1000"),
                directly_attributable: true,
            },
            Line {
                description: "installation".into(),
                amount: money("150"),
                directly_attributable: true,
            },
            Line {
                description: "staff training".into(),
                amount: money("80"),
                directly_attributable: false,
            },
        ];
        assert_eq!(split(&lines, &money("500")), (money("1150"), money("80")));
        assert_eq!(
            split(&lines, &money("5000")),
            (Money::zero(), money("1230"))
        );
    }
}
