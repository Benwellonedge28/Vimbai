//! Rebuilding a projection: built apart from the live one, from pinned authoritative records, and promoted only after
//! independent checks pass.

#[derive(Debug, PartialEq, Eq)]
pub enum Projection {
    Live(u32),
    Candidate(u32),
}

pub fn promote(live: u32, candidate: u32, checks_passed: bool) -> Projection {
    if checks_passed {
        Projection::Live(candidate)
    } else {
        Projection::Live(live)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_check_keeps_the_old_projection() {
        assert_eq!(promote(4, 5, false), Projection::Live(4));
        assert_eq!(promote(4, 5, true), Projection::Live(5));
    }
}
