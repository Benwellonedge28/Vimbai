//! Pending obligations: gaps with evidence are shown as work still to resolve, not as a booked liability, and the part
//! already committed stays visible.

use vimbai_common::Money;

pub struct Obligation {
    pub id: String,
    pub committed: Money,
    pub outstanding: Option<Money>,
}

/// What is booked (committed work only) and which obligations still wait.
pub fn view(obligations: &[Obligation]) -> (Money, Vec<&str>) {
    let booked = obligations.iter().fold(Money::zero(), |sum, obligation| {
        sum.plus(&obligation.committed)
    });
    let waiting = obligations
        .iter()
        .filter(|obligation| obligation.outstanding.is_some())
        .map(|obligation| obligation.id.as_str())
        .collect();
    (booked, waiting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_is_work_not_a_liability() {
        let money = |text: &str| Money::parse(text).unwrap();
        let obligations = vec![Obligation {
            id: "rent".into(),
            committed: money("200"),
            outstanding: Some(money("100")),
        }];
        assert_eq!(view(&obligations), (money("200"), vec!["rent"]));
    }
}
