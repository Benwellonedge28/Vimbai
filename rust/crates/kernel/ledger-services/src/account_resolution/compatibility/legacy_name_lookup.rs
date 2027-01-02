//! The name lookup an older Book relies on, labelled as such. Its answer is never used to seed a role.

use crate::account_resolution::request::{ChartSnapshot, ResolutionRequest};
use crate::account_resolution::resolver::resolve;
use crate::account_resolution::result::Resolution;

pub fn by_name(chart: &ChartSnapshot, words: &str, kind: &str) -> Resolution {
    resolve(chart, &ResolutionRequest::legacy_name(words, kind))
}
