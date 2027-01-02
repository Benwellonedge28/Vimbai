//! A backup chain is complete only if every required predecessor is present, in order, for the same Book. A count that
//! matches does not show it.

pub fn complete(required: &[&str], present_in_order: &[&str]) -> bool {
    required == present_in_order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_reordered_link_breaks_the_chain() {
        assert!(complete(
            &["full", "inc1", "inc2"],
            &["full", "inc1", "inc2"]
        ));
        assert!(!complete(
            &["full", "inc1", "inc2"],
            &["full", "inc2", "inc1"]
        ));
    }
}
