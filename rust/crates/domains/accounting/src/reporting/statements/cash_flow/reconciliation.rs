//! Cash flow reconciliation: opening cash plus the net movement must equal closing cash, at a compatible rate and period.
//! Any residual is shown.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Reconciliation {
    pub residual: Money,
}

pub fn reconcile(
    opening: Option<&Money>,
    net: Option<&Money>,
    closing: Option<&Money>,
    same_period: bool,
) -> Result<Reconciliation, String> {
    let (Some(opening), Some(net), Some(closing)) = (opening, net, closing) else {
        return Err("Opening cash, the net movement and closing cash are all needed.".into());
    };
    if !same_period {
        return Err("The cash figures are for different periods.".into());
    }
    Ok(Reconciliation {
        residual: closing.minus(&opening.plus(net)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_figure_or_period_mismatch_refuses() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            reconcile(
                Some(&money("100")),
                Some(&money("67")),
                Some(&money("167")),
                true
            )
            .unwrap()
            .residual,
            Money::zero()
        );
        assert!(reconcile(Some(&money("100")), None, Some(&money("167")), true).is_err());
        assert!(reconcile(
            Some(&money("100")),
            Some(&money("67")),
            Some(&money("167")),
            false
        )
        .is_err());
    }
}
