//! Computation revisions: a computation is identified by its scoped inputs and policy revision, never by a timestamp or
//! which process ran it.

use super::Revisions;

pub fn identity(at: &Revisions, computation: &str) -> String {
    format!(
        "{computation}@{}:f{}:p{}:l{}",
        at.book, at.fact, at.policy, at.ledger_cut
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_inputs_give_the_same_identity() {
        let at = Revisions::new("book-b", 4, 2, 9);
        assert_eq!(identity(&at, "accruals"), identity(&at.clone(), "accruals"));
        assert_ne!(
            identity(&at, "accruals"),
            identity(&Revisions::new("book-b", 4, 3, 9), "accruals")
        );
    }
}
