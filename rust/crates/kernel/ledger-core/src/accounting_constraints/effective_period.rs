//! Whether a policy applies is decided by the day an event takes effect, not the day it was recorded.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectivePeriod {
    pub from: CivilDate,
    pub until: Option<CivilDate>,
}

impl EffectivePeriod {
    pub fn applies_on(&self, effective: CivilDate) -> bool {
        self.from <= effective && self.until.is_none_or(|end| effective <= end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_december_sale_recorded_in_january_is_under_decembers_policy() {
        let day = |y, m, d| CivilDate::new(y, m, d).unwrap();
        let old = EffectivePeriod {
            from: day(2026, 1, 1),
            until: Some(day(2026, 12, 31)),
        };
        let new = EffectivePeriod {
            from: day(2027, 1, 1),
            until: None,
        };
        let effective = day(2026, 12, 30);
        assert!(old.applies_on(effective));
        assert!(!new.applies_on(effective));
    }
}
