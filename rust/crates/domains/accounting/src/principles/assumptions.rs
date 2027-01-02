//! The underlying assumptions a Book reports on: its basis (accrual or cash), the entity it reports for, whether it is a
//! going concern, its monetary unit and its periods. The set is returned whole or with its missing parts named; cash
//! recognition, accrual measurement and a different entity are never mixed quietly.

pub mod accrual_basis;
pub mod cash_basis;
pub mod economic_entity;
pub mod going_concern;
pub mod monetary_unit;
pub mod periodicity;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssumptionSet {
    pub basis: Option<String>,
    pub entity: Option<String>,
    pub going_concern: Option<bool>,
    pub unit: Option<String>,
    pub calendar: Option<String>,
}

/// The whole set, or the names of what is missing.
pub fn complete(set: &AssumptionSet) -> Result<(), Vec<&'static str>> {
    let mut missing = Vec::new();
    if set.basis.is_none() {
        missing.push("basis");
    }
    if set.entity.is_none() {
        missing.push("entity");
    }
    if set.going_concern.is_none() {
        missing.push("going concern");
    }
    if set.unit.is_none() {
        missing.push("monetary unit");
    }
    if set.calendar.is_none() {
        missing.push("calendar");
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

/// Two views may be combined only when they share basis and entity.
pub fn may_combine(a: &AssumptionSet, b: &AssumptionSet) -> Result<(), String> {
    if a.basis != b.basis {
        return Err("One view is on a different basis from the other.".into());
    }
    if a.entity != b.entity {
        return Err("The views report for different entities.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_set_is_whole_or_names_its_gaps() {
        let mut set = AssumptionSet {
            basis: Some("accrual".into()),
            entity: Some("book-b".into()),
            going_concern: Some(true),
            unit: Some("USD".into()),
            calendar: None,
        };
        assert_eq!(complete(&set).unwrap_err(), vec!["calendar"]);
        set.calendar = Some("gregorian".into());
        assert!(complete(&set).is_ok());
        let cash = AssumptionSet {
            basis: Some("cash".into()),
            ..set.clone()
        };
        assert!(may_combine(&set, &cash).is_err());
    }
}
