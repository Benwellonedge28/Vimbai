//! Substance over form: the treatment proposed follows the arrangement's qualified facts and a documented rationale.
//! The contract's own label and its evidence are kept, but the label does not decide.

pub struct Arrangement {
    pub label: String,
    pub transfers_control: bool,
    pub financing_component: bool,
}

pub fn propose(arrangement: &Arrangement) -> (&'static str, String) {
    let treatment = match (
        arrangement.transfers_control,
        arrangement.financing_component,
    ) {
        (true, true) => "sale_with_financing",
        (true, false) => "sale",
        (false, true) => "secured_borrowing",
        (false, false) => "service_or_rental",
    };
    (
        treatment,
        format!(
            "Proposed from the facts; the contract calls itself {}.",
            arrangement.label
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lease_that_transfers_control_is_a_sale() {
        let (treatment, rationale) = propose(&Arrangement {
            label: "rental agreement".into(),
            transfers_control: true,
            financing_component: true,
        });
        assert_eq!(treatment, "sale_with_financing");
        assert!(rationale.contains("rental agreement"));
    }
}
