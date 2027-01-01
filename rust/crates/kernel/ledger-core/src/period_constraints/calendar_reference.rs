//! The calendar a Book's periods follow, by name, edition and time zone. A historical period is read by the edition it names; if that
//! edition is not available, the period is unresolved rather than read by the current one.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarRef {
    pub name: String,
    pub edition: u32,
    pub time_zone: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved<'a> {
    Found(&'a CalendarRef),
    Unresolved,
}

pub fn resolve<'a>(registry: &'a [CalendarRef], name: &str, edition: u32) -> Resolved<'a> {
    registry
        .iter()
        .find(|one| one.name == name && one.edition == edition)
        .map_or(Resolved::Unresolved, Resolved::Found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_naming_edition_one_is_not_read_by_edition_two() {
        let registry = [CalendarRef {
            name: "C".into(),
            edition: 2,
            time_zone: "Africa/Harare".into(),
        }];
        assert_eq!(resolve(&registry, "C", 1), Resolved::Unresolved);
        assert!(matches!(resolve(&registry, "C", 2), Resolved::Found(_)));
    }
}
