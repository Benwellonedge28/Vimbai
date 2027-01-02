//! The bookkeeping workflow: capture, classify, recognise, approve, submit and confirm the outcome, with a checkpoint at
//! each step so it can resume. It never pays anyone.

pub const STEPS: [&str; 6] = [
    "capture",
    "classify",
    "recognise",
    "approve",
    "submit",
    "outcome",
];

pub fn resume_after(checkpoint: Option<&str>) -> Option<&'static str> {
    match checkpoint {
        None => Some(STEPS[0]),
        Some(done) => STEPS
            .iter()
            .position(|step| *step == done)
            .and_then(|index| STEPS.get(index + 1).copied()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workflow_resumes_at_the_next_step() {
        assert_eq!(resume_after(None), Some("capture"));
        assert_eq!(resume_after(Some("approve")), Some("submit"));
        assert_eq!(resume_after(Some("outcome")), None);
        assert!(!STEPS.contains(&"pay"));
    }
}
