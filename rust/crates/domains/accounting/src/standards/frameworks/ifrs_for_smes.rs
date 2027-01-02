//! IFRS for SMEs: used only under an explicit, eligible and approved edition. Being small does not switch it on, and it
//! does not decide a legal obligation.

#[path = "ifrs_for_smes/module-requirements.rs"]
pub mod module_requirements;
pub mod simplifications;

pub fn enabled(
    explicitly_selected: bool,
    eligibility_evidence: bool,
    edition_approved: bool,
    _small_by_size: bool,
) -> bool {
    explicitly_selected && eligibility_evidence && edition_approved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_alone_does_not_enable_it() {
        assert!(!enabled(false, true, true, true));
        assert!(enabled(true, true, true, false));
    }
}
