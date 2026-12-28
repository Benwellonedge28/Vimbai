//! Whether a note or coin is still issued, and whether it is still accepted. The two are different questions.

use vimbai_common::temporal::CivilDate;

use super::Denomination;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CirculationStatus {
    NotYetIssued,
    Issued,
    /// No new ones come, and those that are there are still money.
    NoLongerIssued,
    /// It is no longer accepted as money. Whether it can still be handed in is told by the exchange terms.
    Withdrawn,
}

impl Denomination {
    pub fn status_on(&self, day: CivilDate) -> CirculationStatus {
        if self.accepted.first().is_some_and(|first| day < first) {
            CirculationStatus::NotYetIssued
        } else if !self.accepted.includes(day) {
            CirculationStatus::Withdrawn
        } else if self.last_issued.is_some_and(|last| last < day) {
            CirculationStatus::NoLongerIssued
        } else {
            CirculationStatus::Issued
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::CurrencyId;
    use crate::registry::bundled;

    #[test]
    fn a_note_that_is_no_longer_issued_is_still_money() {
        let status = |currency: &str, face: &str, series: &str, (y, m, d)| {
            let id = CurrencyId::parse(currency).expect("an identity");
            let face = vimbai_common::Money::parse(face).expect("a value");
            let mut all = bundled().denominations().iter();
            let one = all
                .find(|one| one.currency == id && one.face == face && one.series == series)
                .expect("a note");
            one.status_on(CivilDate::new(y, m, d).expect("a day"))
        };
        let large = |day| status("iso4217/EUR", "500", "", day);
        assert_eq!(large((2018, 1, 1)), CirculationStatus::Issued);
        assert_eq!(large((2026, 1, 1)), CirculationStatus::NoLongerIssued);
        let kwacha = |series, day| status("iso4217/ZMW", "50", series, day);
        assert_eq!(
            kwacha("2025", (2025, 3, 30)),
            CirculationStatus::NotYetIssued
        );
        assert_eq!(kwacha("2025", (2026, 4, 1)), CirculationStatus::Issued);
        assert_eq!(kwacha("2012", (2026, 4, 1)), CirculationStatus::Withdrawn);
    }
}
