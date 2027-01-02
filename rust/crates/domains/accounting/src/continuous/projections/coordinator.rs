//! The projection coordinator: builds from pinned facts and a verified posting cut, and a fence lets only one matching
//! projection version be active.

#[derive(Debug, Default)]
pub struct Fence {
    pub active: Option<(u64, u64)>,
}

impl Fence {
    /// Activate a projection version built at a posting cut; a version built at another cut is refused.
    pub fn activate(
        &mut self,
        version: u64,
        built_at_cut: u64,
        verified_cut: u64,
    ) -> Result<(), String> {
        if built_at_cut != verified_cut {
            return Err(format!("Version {version} was built at cut {built_at_cut}, not the verified cut {verified_cut}."));
        }
        self.active = Some((version, built_at_cut));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_version_becomes_active() {
        let mut fence = Fence::default();
        assert!(fence.activate(2, 9, 10).is_err());
        fence.activate(3, 10, 10).unwrap();
        assert_eq!(fence.active, Some((3, 10)));
    }
}
