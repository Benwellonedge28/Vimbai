//! The names of the months of each calendar, written in Latin letters.

use crate::systems::CalendarSystem;

const COMMON: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const COPTIC: [&str; 13] = [
    "Thout",
    "Paopi",
    "Hathor",
    "Kiahk",
    "Tobi",
    "Meshir",
    "Paremhat",
    "Parmouti",
    "Pashons",
    "Paoni",
    "Epip",
    "Mesori",
    "Pi Kogi Enavot",
];
const ETHIOPIAN: [&str; 13] = [
    "Meskerem", "Tikimt", "Hidar", "Tahsas", "Tir", "Yekatit", "Megabit", "Miazia", "Ginbot",
    "Sene", "Hamle", "Nehase", "Pagumen",
];
const HEBREW: [&str; 13] = [
    "Tishri", "Heshvan", "Kislev", "Tevet", "Shevat", "Adar I", "Adar II", "Nisan", "Iyar",
    "Sivan", "Tammuz", "Av", "Elul",
];
const INDIAN: [&str; 12] = [
    "Chaitra",
    "Vaisakha",
    "Jyaistha",
    "Asadha",
    "Sravana",
    "Bhadra",
    "Asvina",
    "Kartika",
    "Agrahayana",
    "Pausha",
    "Magha",
    "Phalguna",
];
const ISLAMIC: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabi al-Awwal",
    "Rabi al-Thani",
    "Jumada al-Ula",
    "Jumada al-Thani",
    "Rajab",
    "Shaban",
    "Ramadan",
    "Shawwal",
    "Dhu al-Qadah",
    "Dhu al-Hijjah",
];
const PERSIAN: [&str; 12] = [
    "Farvardin",
    "Ordibehesht",
    "Khordad",
    "Tir",
    "Mordad",
    "Shahrivar",
    "Mehr",
    "Aban",
    "Azar",
    "Dey",
    "Bahman",
    "Esfand",
];

/// Empty for a number the calendar has no month for. `leap` says whether the year is one with two months of Adar.
pub fn month_name(system: CalendarSystem, month: u8, leap: bool) -> &'static str {
    let names: &[&str] = match system {
        CalendarSystem::Buddhist | CalendarSystem::Japanese | CalendarSystem::Julian => &COMMON,
        CalendarSystem::Coptic => &COPTIC,
        CalendarSystem::Ethiopian => &ETHIOPIAN,
        CalendarSystem::Hebrew if month == 7 && !leap => return "Adar",
        CalendarSystem::Hebrew => &HEBREW,
        CalendarSystem::Indian => &INDIAN,
        CalendarSystem::Islamic | CalendarSystem::UmmAlQura => &ISLAMIC,
        CalendarSystem::Persian => &PERSIAN,
    };
    let place = usize::from(month).checked_sub(1);
    place
        .and_then(|place| names.get(place))
        .copied()
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_month_of_every_calendar_has_a_name_of_its_own() {
        for system in CalendarSystem::ALL {
            let names: Vec<_> = (1..=system.months())
                .map(|one| month_name(system, one, true))
                .collect();
            let mut different = names.clone();
            different.sort_unstable();
            different.dedup();
            assert!(
                different.len() == names.len() && !names.contains(&""),
                "{names:?}"
            );
            assert_eq!(month_name(system, system.months() + 1, true), "");
            assert_eq!(month_name(system, 0, true), "");
        }
        assert_eq!(month_name(CalendarSystem::Hebrew, 7, false), "Adar");
    }
}
