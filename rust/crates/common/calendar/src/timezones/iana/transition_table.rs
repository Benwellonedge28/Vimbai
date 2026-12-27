//! When a zone changed its clocks, worked out from its eras and rules.
//!
//! The order of the steps is that of `zic`, the program that comes with the database, because the rules only have their meaning there.

use super::tzdb_line::{Clock, Era, Point, Rule, Saving};

/// The rules of one zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::timezones) struct Table {
    eras: Vec<Kept>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Kept {
    line: &'static str,
    rules: Vec<&'static str>,
}

/// From this moment, in seconds since 1970, the clock is so many seconds ahead of universal time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::timezones) struct Change {
    pub(in crate::timezones) at: i64,
    pub(in crate::timezones) offset: i64,
}

/// Universal time of a time on another clock.
fn universal(written: i64, clock: Clock, standard: i64, save: i64) -> i64 {
    match clock {
        Clock::Universal => written,
        Clock::Standard => written - standard,
        Clock::Wall => written - standard - save,
    }
}

impl Table {
    pub(super) fn read(
        eras: &[&'static str],
        rules: impl Fn(&str) -> Vec<&'static str>,
    ) -> Option<Self> {
        let mut kept = Vec::with_capacity(eras.len());
        for line in eras {
            let rules = match Era::read(line)?.saving {
                Saving::Fixed(_) => Vec::new(),
                Saving::Named(name) => rules(name),
            };
            let readable = rules.iter().all(|rule| Rule::read(rule).is_some());
            if !readable
                || (rules.is_empty() && matches!(Era::read(line)?.saving, Saving::Named(_)))
            {
                return None;
            }
            kept.push(Kept { line, rules });
        }
        Some(Self { eras: kept })
    }

    /// The offset before the first change, and every change up to the end of a year.
    pub(in crate::timezones) fn until(&self, last_year: u16) -> (i64, Vec<Change>) {
        let mut changes = Vec::new();
        let mut before_all = 0;
        let mut start = None;
        for (place, kept) in self.eras.iter().enumerate() {
            let Some(era) = Era::read(kept.line) else {
                break;
            };
            if place == 0 {
                before_all = era.standard;
            }
            let save = match era.saving {
                Saving::Fixed(save) => {
                    let offset = era.standard + save;
                    match start {
                        Some(at) => changes.push(Change { at, offset }),
                        None => before_all = offset,
                    }
                    save
                }
                Saving::Named(_) => {
                    let rules: Vec<_> = kept
                        .rules
                        .iter()
                        .filter_map(|one| Rule::read(one))
                        .collect();
                    follow(&era, &rules, start, last_year, &mut changes)
                }
            };
            let Some((year, until)) = era.until else {
                break;
            };
            let Some(written) = until.in_year(year) else {
                break;
            };
            start = Some(universal(written, until.clock, era.standard, save));
            if year > last_year {
                break;
            }
        }
        changes.sort_by_key(|change| change.at);
        (before_all, tidied(before_all, changes))
    }
}

/// Adds the changes of one era with rules, and answers what its summer time was at the end.
fn follow(
    era: &Era,
    rules: &[Rule],
    start: Option<i64>,
    last_year: u16,
    changes: &mut Vec<Change>,
) -> i64 {
    let mut save = 0;
    let mut at_start = era.standard;
    // the start of the era is a change of its own, unless a rule falls on it
    let mut start_waits = start;
    let first_year = rules
        .iter()
        .map(|rule| rule.first)
        .min()
        .unwrap_or(last_year);
    let end_year = era.until.map_or(last_year, |(year, _)| year.min(last_year));
    'years: for year in first_year..=end_year {
        let mut todo: Vec<(i64, Point, i64)> = rules
            .iter()
            .filter(|rule| (rule.first..=rule.last).contains(&year))
            .filter_map(|rule| Some((rule.at.in_year(year)?, rule.at, rule.save)))
            .collect();
        while !todo.is_empty() {
            // which comes first depends on the summer time that holds now
            let moment =
                |one: &(i64, Point, i64)| universal(one.0, one.1.clock, era.standard, save);
            let next = (0..todo.len()).min_by_key(|place| moment(&todo[*place]));
            let Some(next) = next else { break };
            let at = moment(&todo[next]);
            let end = era.until.and_then(|(year, until)| {
                Some(universal(
                    until.in_year(year)?,
                    until.clock,
                    era.standard,
                    save,
                ))
            });
            if end.is_some_and(|end| at >= end) {
                break 'years;
            }
            save = todo.swap_remove(next).2;
            let offset = era.standard + save;
            if start_waits.is_some_and(|start| at < start) {
                at_start = offset;
                continue;
            }
            if start_waits == Some(at) {
                start_waits = None;
            }
            changes.push(Change { at, offset });
        }
    }
    if let Some(at) = start_waits {
        changes.push(Change {
            at,
            offset: at_start,
        });
    }
    save
}

/// Leaves out what changes nothing, and a change that another one overtakes before the clock on the wall reached it.
fn tidied(before_all: i64, changes: Vec<Change>) -> Vec<Change> {
    let mut kept: Vec<Change> = Vec::with_capacity(changes.len());
    for change in changes {
        let earlier = kept.len().checked_sub(2).and_then(|place| kept.get(place));
        let before_last = earlier.map_or(before_all, |one| one.offset);
        match kept.last_mut() {
            Some(last) if change.at + last.offset <= last.at + before_last => {
                last.offset = change.offset;
            }
            Some(last) if last.offset == change.offset => {}
            None if change.offset == before_all => {}
            _ => kept.push(change),
        }
    }
    let mut before = before_all;
    kept.retain(|change| std::mem::replace(&mut before, change.offset) != change.offset);
    kept
}
