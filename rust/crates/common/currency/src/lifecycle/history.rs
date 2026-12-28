//! What happened, in order.

use vimbai_common::temporal::CivilDate;

use crate::identity::CurrencyId;
use crate::registry::CurrencyRegistry;

/// Worked out from the period of use, the changes and the exchange terms, so that no day is written down twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LifecycleEvent {
    Introduced {
        on: CivilDate,
    },
    /// From this day the other money counts.
    ReplacedBy {
        on: CivilDate,
        currency: CurrencyId,
    },
    /// The last day it was money.
    LastDay {
        on: CivilDate,
    },
    /// The last day it can be handed in at one place.
    ExchangeEnds {
        on: CivilDate,
        at: String,
    },
}

impl LifecycleEvent {
    pub fn day(&self) -> CivilDate {
        match self {
            Self::Introduced { on }
            | Self::ReplacedBy { on, .. }
            | Self::LastDay { on }
            | Self::ExchangeEnds { on, .. } => *on,
        }
    }
}

impl CurrencyRegistry {
    /// Only what has a day on record, the earliest first.
    pub fn history_of(&self, id: &CurrencyId) -> Vec<LifecycleEvent> {
        let mut all = Vec::new();
        if let Some(currency) = self.by_identity(id) {
            let period = currency.period;
            all.extend(period.first().map(|on| LifecycleEvent::Introduced { on }));
            all.extend(self.successor(id).map(|change| LifecycleEvent::ReplacedBy {
                on: change.effective(),
                currency: change.to().clone(),
            }));
            all.extend(period.last().map(|on| LifecycleEvent::LastDay { on }));
        }
        for terms in self.redemptions().iter().filter(|one| one.currency == *id) {
            all.extend(terms.last.map(|on| LifecycleEvent::ExchangeEnds {
                on,
                at: terms.at.clone(),
            }));
        }
        all.sort_by_key(LifecycleEvent::day);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    #[test]
    fn the_guilder_ended_in_steps() {
        let id = CurrencyId::parse("historical/ANG").expect("an identity");
        let history = bundled().history_of(&id);
        let days: Vec<_> = history.iter().map(|one| one.day().to_string()).collect();
        assert_eq!(
            days,
            ["2025-03-31", "2025-06-30", "2026-03-31", "2055-03-31"]
        );
        assert!(
            matches!(&history[0], LifecycleEvent::ReplacedBy { currency, .. } if currency.key() == "XCG")
        );
        assert!(
            matches!(&history[3], LifecycleEvent::ExchangeEnds { at, .. } if at.contains("Centrale Bank"))
        );
    }
}
