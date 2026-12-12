//! Cap commit eligibility at the next effective time boundary in the admitted authority.

use crate::{context::builder::SecurityContext, policies::registry::StoredAuthority};

pub(crate) fn limit(
    context: &SecurityContext,
    authority: &StoredAuthority,
    admission_micros: i64,
    upper_micros: i64,
) -> i64 {
    authority
        .changing_at(context)
        .filter(|&transition| transition > admission_micros)
        .fold(upper_micros, i64::min)
}
