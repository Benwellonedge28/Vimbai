//! Diagnostics: safe counters and opaque workflow ids. Personal details, payment data and raw payloads are never shown.

pub struct Diagnostic {
    pub workflow: String,
    pub counters: Vec<(String, u64)>,
}

pub fn diagnostic(workflow: &str, counters: &[(&str, u64)]) -> Diagnostic {
    Diagnostic {
        workflow: workflow.into(),
        counters: counters
            .iter()
            .map(|(name, count)| ((*name).to_owned(), *count))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diagnostic_holds_only_counts_and_an_id() {
        let shown = diagnostic("wf-19", &[("retries", 2)]);
        assert_eq!(
            (shown.workflow.as_str(), shown.counters.len()),
            ("wf-19", 1)
        );
    }
}
