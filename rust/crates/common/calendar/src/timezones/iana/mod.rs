//! The IANA Time Zone Database, as the file `tzdata.zi` that IANA publishes.

mod transition_table;
mod tzdb_line;
mod tzdb_version;
mod zone_index;

pub(super) use transition_table::Table;
pub use tzdb_version::version;
pub use zone_index::names;
pub(super) use zone_index::{canonical, find};

/// The file as it was published. A new edition replaces it as a whole.
const TZDB: &str = include_str!("tzdata.zi");
