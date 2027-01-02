//! The older analytics module answers with convenient figures and a health word. Those answers are advice: an exact check from the
//! kernel is what decides, and a legacy answer never stands in for one.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// From the legacy module.
    Advisory,
    /// From an exact kernel check.
    Decided,
}

pub fn standing_of_legacy_answer() -> Standing {
    Standing::Advisory
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_legacy_answer_is_only_advice() {
        assert_eq!(standing_of_legacy_answer(), Standing::Advisory);
        assert_ne!(standing_of_legacy_answer(), Standing::Decided);
    }
}
