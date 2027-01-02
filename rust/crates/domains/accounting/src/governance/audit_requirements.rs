//! Audit requirements: references to immutable audit evidence with the coverage it actually has. Formal assurance and the
//! auditor's role belong elsewhere.

pub fn coverage(items: usize, with_evidence: usize) -> String {
    format!("{with_evidence} of {items} items have audit evidence; this is not an audit opinion")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_is_not_assurance() {
        assert!(coverage(10, 7).contains("not an audit opinion"));
    }
}
