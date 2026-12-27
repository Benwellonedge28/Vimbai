//! Finding a zone by its name.

use super::transition_table::Table;
use super::TZDB;
use crate::CalendarError;

/// The name of the zone that a name leads to, when both are only two names of one zone.
fn led_to(name: &str) -> Option<&'static str> {
    TZDB.lines().find_map(|line| {
        let mut words = line.split(' ');
        let (kind, target, own) = (words.next()?, words.next()?, words.next()?);
        (kind == "L" && own.eq_ignore_ascii_case(name)).then_some(target)
    })
}

fn zones() -> impl Iterator<Item = &'static str> {
    TZDB.lines()
        .filter_map(|line| line.strip_prefix("Z "))
        .filter_map(|line| line.split(' ').next())
}

/// Every name in the database, in order.
pub fn names() -> Vec<&'static str> {
    let links = TZDB
        .lines()
        .filter_map(|line| line.strip_prefix("L "))
        .filter_map(|line| line.split(' ').nth(1));
    let mut names: Vec<_> = zones().chain(links).collect();
    names.sort_unstable();
    names
}

/// The name as the database writes it.
pub(in crate::timezones) fn canonical(name: &str) -> Option<&'static str> {
    names()
        .into_iter()
        .find(|own| own.eq_ignore_ascii_case(name))
}

/// The rules of a zone, under any of its names.
pub(in crate::timezones) fn find(name: &str) -> Result<Table, CalendarError> {
    let unknown = || CalendarError::Unreadable(name.to_owned());
    // a name can lead to a name that leads further
    let mut own = name;
    for _ in 0..4 {
        match led_to(own) {
            Some(target) => own = target,
            None => break,
        }
    }
    let zone = zones()
        .find(|zone| zone.eq_ignore_ascii_case(own))
        .ok_or_else(unknown)?;
    let start = format!("Z {zone} ");
    let mut lines = TZDB.lines().skip_while(|line| !line.starts_with(&start));
    let first = lines
        .next()
        .and_then(|line| line.strip_prefix(&start))
        .ok_or_else(unknown)?;
    let is_more = |line: &&str| line.starts_with(|sign: char| sign == '-' || sign.is_ascii_digit());
    let eras: Vec<_> = std::iter::once(first)
        .chain(lines.take_while(is_more))
        .collect();
    Table::read(&eras, |name| {
        let start = format!("R {name} ");
        TZDB.lines()
            .filter_map(|line| line.strip_prefix(&start))
            .collect()
    })
    .ok_or_else(unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_leads_to_rules_that_can_be_read() {
        let names = names();
        assert!(names.len() > 590, "{}", names.len());
        for name in names {
            assert!(find(name).is_ok(), "{name}");
        }
        assert_eq!(canonical("africa/harare"), Some("Africa/Harare"));
        assert_eq!(canonical("Africa/Nowhere"), None);
        assert!(find("Africa/Nowhere").is_err());
        assert!(find("").is_err());
    }
}
