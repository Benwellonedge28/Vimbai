//! Compliance status: which owner policy was checked and how much evidence the check covered. Finding nothing never
//! certifies that anyone is compliant.

pub fn status(policy: &str, covered: usize, total: usize, findings: usize) -> String {
    format!("{policy}: {covered} of {total} items checked, {findings} findings; this is not a certification")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_findings_is_not_a_certificate() {
        assert!(status("retention", 40, 50, 0).contains("not a certification"));
    }
}
