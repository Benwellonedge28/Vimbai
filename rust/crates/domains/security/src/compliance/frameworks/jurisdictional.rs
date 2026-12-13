//! Qualify each operator-reviewed obligation by jurisdiction and revision.

use crate::foundation::validation::identifier;

pub(super) fn admits(reference: &str) -> bool {
    let mut parts = reference.split(':');
    let (Some(jurisdiction), Some(instrument), Some(revision), Some(provision), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return false;
    };
    let mut codes = jurisdiction.split('-');
    let Some(country) = codes.next() else {
        return false;
    };
    country.len() == 2
        && country.bytes().all(|byte| byte.is_ascii_uppercase())
        && codes.all(|code| {
            !code.is_empty()
                && code
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
        && [instrument, revision, provision]
            .into_iter()
            .all(|part| identifier(part).is_ok())
}
