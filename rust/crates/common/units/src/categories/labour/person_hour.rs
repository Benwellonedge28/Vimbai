//! Hours of people and of machines. A person-day has no fixed number of hours: that is agreed, or set by law.

use crate::prefixes::PrefixPolicy;
use crate::systems::system_definition::Table;

pub(crate) const WORKED: Table = Table {
    namespace: "labour",
    prefixes: PrefixPolicy::None,
    source: "Common usage",
    rows: &[
        (
            "person_hour",
            "person-hour",
            "person-hour",
            "person-hours",
            "labour",
            "3600",
            &["man-hour", "man-hours", "labour hour", "labour hours"],
        ),
        (
            "person_day",
            "person-day",
            "person-day",
            "person-days",
            "working_days",
            "1",
            &["man-day", "man-days"],
        ),
        (
            "machine_hour",
            "machine-hour",
            "machine-hour",
            "machine-hours",
            "machine_time",
            "3600",
            &["machine hour", "machine hours"],
        ),
    ],
};
