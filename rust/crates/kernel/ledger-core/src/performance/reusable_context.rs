//! A prepared check can be reused only for the same plan, the same access and the same cut, while nothing it relied on has moved.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedContext {
    pub plan_edition: u32,
    pub access: String,
    pub cut: u64,
}

pub fn may_reuse(
    prepared: &PreparedContext,
    wanted: &PreparedContext,
    still_current: bool,
) -> bool {
    prepared == wanted && still_current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_context_from_another_cut_is_not_reused() {
        let ready = PreparedContext {
            plan_edition: 1,
            access: "read:b".into(),
            cut: 40,
        };
        assert!(may_reuse(&ready, &ready.clone(), true));
        assert!(!may_reuse(
            &ready,
            &PreparedContext {
                cut: 41,
                ..ready.clone()
            },
            true
        ));
        assert!(!may_reuse(&ready, &ready.clone(), false));
    }
}
