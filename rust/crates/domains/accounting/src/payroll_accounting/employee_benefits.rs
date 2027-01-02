//! Employee benefits: the employer's obligation, the employee's contribution, any provision and the evidence of payment are
//! separate. A benefit with no valuation has an unknown value.

use vimbai_common::Money;

pub struct Benefit {
    pub kind: String,
    pub valuation: Option<Money>,
    pub employee_contribution: Money,
    pub paid_evidence: Option<String>,
}

impl Benefit {
    pub fn employer_obligation(&self) -> Option<Money> {
        self.valuation
            .as_ref()
            .map(|value| value.minus(&self.employee_contribution))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_valuation_no_obligation_figure() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut benefit = Benefit {
            kind: "medical".into(),
            valuation: None,
            employee_contribution: money("20"),
            paid_evidence: None,
        };
        assert_eq!(benefit.employer_obligation(), None);
        benefit.valuation = Some(money("100"));
        assert_eq!(benefit.employer_obligation(), Some(money("80")));
    }
}
