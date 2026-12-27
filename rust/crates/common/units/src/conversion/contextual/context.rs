//! What somebody knows about the thing that is measured.

use vimbai_common::temporal::CivilDate;
use vimbai_common::validation::WorkBudget;

use crate::derived::Unit;
use crate::quantities::Quantity;
use crate::UnitError;

/// One quantity for one of another: 0.92 kg/L for an oil, 12 item/carton for a carton, 7.5 person-hour/person-day for an agreement.
///
/// Vimbai never supplies one. A litre is not taken for a kilogram.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    rate: Quantity,
    source: String,
    first: Option<CivilDate>,
    last: Option<CivilDate>,
}

impl Relation {
    pub fn new(rate: Quantity, source: &str) -> Result<Self, UnitError> {
        let wrong = |why: &str| Err(UnitError::InvalidContext(why.to_owned()));
        if rate.is_zero() || rate.is_negative() {
            return wrong("how much one is of the other has to be more than nothing");
        }
        if source.trim().is_empty() {
            return wrong("it was not said who knows how much one is of the other");
        }
        Ok(Self {
            rate,
            source: source.trim().to_owned(),
            first: None,
            last: None,
        })
    }

    /// The days on which it holds. Nothing means without a beginning or an end.
    pub fn valid(
        mut self,
        first: Option<CivilDate>,
        last: Option<CivilDate>,
    ) -> Result<Self, UnitError> {
        if first.zip(last).is_some_and(|(first, last)| last < first) {
            return Err(UnitError::InvalidContext("it ends before it begins".into()));
        }
        (self.first, self.last) = (first, last);
        Ok(self)
    }

    pub fn rate(&self) -> &Quantity {
        &self.rate
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

impl Quantity {
    /// Turns litres into kilograms, or kilograms into litres, with what is known about them on a day.
    pub fn by(
        &self,
        relation: &Relation,
        to: &Unit,
        on: CivilDate,
        budget: &mut WorkBudget,
    ) -> Result<Self, UnitError> {
        let too_early = relation.first.is_some_and(|first| on < first);
        if too_early || relation.last.is_some_and(|last| last < on) {
            return Err(UnitError::InvalidContext(format!(
                "what {} says does not hold on {on}",
                relation.source
            )));
        }
        for way in [Self::times, Self::over] {
            let answer = way(self, &relation.rate, budget)?;
            if answer.unit().dimensions() == to.dimensions() {
                return answer.convert(to, budget);
            }
        }
        Err(UnitError::Incompatible {
            from: self.unit().to_string(),
            to: to.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    fn day(day: u8) -> CivilDate {
        CivilDate::new(2027, 1, day).expect("a day")
    }

    #[test]
    fn litres_become_kilograms_only_with_a_density() {
        let oil = Relation::new(of("0.92", "kg/L"), "the supplier").expect("a relation");
        let convert = |quantity: Quantity, to: &str| {
            quantity.by(&oil, of("1", to).unit(), day(1), &mut budget())
        };
        assert_eq!(convert(of("200", "L"), "kg"), Ok(of("184", "kg")));
        assert_eq!(convert(of("184000", "g"), "L"), Ok(of("200", "L")));
        assert_eq!(convert(of("1", "m^3"), "t"), Ok(of("0.92", "t")));
        assert!(convert(of("1", "ha"), "kg").is_err());
        // the same method for packages and agreed working days
        let agreed = Relation::new(of("7.5", "person-hour/person-day"), "the agreement");
        let hours = of("4", "person-day").by(
            &agreed.expect("a relation"),
            of("1", "person-hour").unit(),
            day(1),
            &mut budget(),
        );
        assert_eq!(hours, Ok(of("30", "person-hour")));
    }

    #[test]
    fn it_holds_only_on_its_days() {
        let relation = || Relation::new(of("12", "item/carton"), "the maker").expect("a relation");
        let known = relation().valid(Some(day(5)), Some(day(9))).expect("days");
        let on = |on| of("3", "carton").by(&known, of("1", "item").unit(), on, &mut budget());
        assert_eq!(on(day(5)), Ok(of("36", "item")));
        assert_eq!(on(day(9)), Ok(of("36", "item")));
        assert!(matches!(on(day(4)), Err(UnitError::InvalidContext(_))));
        assert!(matches!(on(day(10)), Err(UnitError::InvalidContext(_))));
        assert!(relation().valid(Some(day(9)), Some(day(5))).is_err());
        assert!(Relation::new(of("0", "kg/L"), "nobody").is_err());
        assert!(Relation::new(of("1", "kg/L"), " ").is_err());
    }
}
