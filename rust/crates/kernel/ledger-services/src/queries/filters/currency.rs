//! Lines in the currencies named. The Book's own money is named by the empty code; it is not assumed to be any other.

use crate::queries::result::Row;

pub fn keeps(currencies: &[String], row: &Row) -> bool {
    currencies.contains(&row.currency)
}
