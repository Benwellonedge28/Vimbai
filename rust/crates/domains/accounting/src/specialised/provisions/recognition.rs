//! Recognising a provision: only a qualified present obligation under the approved policy. A budget for contingencies is
//! not one.

pub fn recognise(
    present_obligation: bool,
    outflow_probable: bool,
    reliable_estimate: bool,
    budget_line_only: bool,
) -> bool {
    !budget_line_only && present_obligation && outflow_probable && reliable_estimate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_contingency_is_not_a_provision() {
        assert!(!recognise(false, true, true, true));
        assert!(recognise(true, true, true, false));
    }
}
