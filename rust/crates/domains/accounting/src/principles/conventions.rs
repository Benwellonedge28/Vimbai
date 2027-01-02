//! Conventions: consistency, expense attribution, full disclosure, materiality, prudence and substance over form. Each
//! gives a signal about a treatment; none overrides the framework a Book has selected or changes a fact.

pub mod consistency;
pub mod expense_attribution;
pub mod full_disclosure;
pub mod materiality;
pub mod prudence;
pub mod substance_over_form;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    pub convention: &'static str,
    pub note: String,
}

/// Collect signals beside a treatment; the treatment comes back unchanged.
pub fn annotate(treatment: &str, signals: Vec<Signal>) -> (String, Vec<Signal>) {
    (treatment.to_owned(), signals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signal_does_not_change_the_treatment() {
        let (treatment, signals) = annotate(
            "accrual",
            vec![Signal {
                convention: "prudence",
                note: "estimate uncertain".into(),
            }],
        );
        assert_eq!(treatment, "accrual");
        assert_eq!(signals.len(), 1);
    }
}
