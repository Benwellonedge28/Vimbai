//! Prudence: caution backed by evidence under uncertainty is kept apart from deliberate understatement and reserves
//! nobody can support.

#[derive(Debug, PartialEq, Eq)]
pub enum Caution {
    Evidenced,
    Unsupported,
}

pub fn judge(uncertainty_documented: bool, estimate_evidence: bool) -> Caution {
    if uncertainty_documented && estimate_evidence {
        Caution::Evidenced
    } else {
        Caution::Unsupported
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reserve_needs_its_evidence() {
        assert_eq!(judge(true, true), Caution::Evidenced);
        assert_eq!(judge(true, false), Caution::Unsupported);
        assert_eq!(judge(false, false), Caution::Unsupported);
    }
}
