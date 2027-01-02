//! Disclosing a correction: the scoped reason and the authority for the earlier and current editions are attached to
//! reporting. Nothing is published automatically.

pub struct Disclosure<'a> {
    pub reason: &'a str,
    pub previous_edition: u32,
    pub current_edition: u32,
    pub published: bool,
}

pub fn prepare(reason: &str, previous_edition: u32) -> Disclosure<'_> {
    Disclosure {
        reason,
        previous_edition,
        current_edition: previous_edition + 1,
        published: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disclosure_is_prepared_not_published() {
        assert!(!prepare("pricing error", 1).published);
    }
}
