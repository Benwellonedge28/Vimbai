//! How a currency stands on a day.

use vimbai_common::temporal::CivilDate;

use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;

/// Several may hold at once: in January 2026 the lev was in use and being replaced, and could be handed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LifecycleStatus {
    NotYetIntroduced,
    InUse,
    /// The money that comes after it already counts.
    BeingReplaced,
    Ended,
    /// It can be handed in somewhere, whether or not it is still in use.
    Redeemable,
}

impl LifecycleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotYetIntroduced => "not_yet_introduced",
            Self::InUse => "in_use",
            Self::BeingReplaced => "being_replaced",
            Self::Ended => "ended",
            Self::Redeemable => "redeemable",
        }
    }
}

impl CurrencyRegistry {
    /// Everything that holds on that day. Empty for a currency that is not here.
    pub fn status_on(&self, id: &CurrencyId, day: CivilDate) -> Vec<LifecycleStatus> {
        let Some(currency) = self.by_identity(id) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        if currency.period.first().is_some_and(|first| day < first) {
            all.push(LifecycleStatus::NotYetIntroduced);
        } else if currency.period.includes(day) {
            all.push(LifecycleStatus::InUse);
            let replaced = self.successor(id);
            if replaced.is_some_and(|change| change.effective() <= day) {
                all.push(LifecycleStatus::BeingReplaced);
            }
        } else {
            all.push(LifecycleStatus::Ended);
        }
        if self.exchanged_at(id, day).next().is_some() {
            all.push(LifecycleStatus::Redeemable);
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::LifecycleStatus::{BeingReplaced, Ended, InUse, NotYetIntroduced, Redeemable};
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn several_things_hold_at_once() {
        let of = |id: &str, year, month, of_month| {
            let id = CurrencyId::parse(id).expect("an identity");
            let day = CivilDate::new(year, month, of_month).expect("a day");
            bundled().status_on(&id, day)
        };
        assert_eq!(of("historical/BGN", 2025, 12, 31), [InUse]);
        assert_eq!(
            of("historical/BGN", 2026, 1, 10),
            [InUse, BeingReplaced, Redeemable]
        );
        assert_eq!(of("historical/BGN", 2026, 12, 1), [Ended, Redeemable]);
        assert_eq!(of("historical/ZWD", 2026, 12, 1), [Ended]);
        assert_eq!(of("iso4217/ZWG", 2024, 4, 4), [NotYetIntroduced]);
        assert!(of("iso4217/QQQ", 2026, 12, 1).is_empty());
    }
}
