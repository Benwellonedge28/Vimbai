//! A result cut short is marked partial with where to carry on; it is never passed off as whole.

use crate::foundation::completeness::Completeness;

pub fn cut<T: Clone>(rows: &[T], limit: usize) -> (Vec<T>, Completeness, Option<usize>) {
    if rows.len() <= limit {
        (rows.to_vec(), Completeness::Complete, None)
    } else {
        (rows[..limit].to_vec(), Completeness::Partial, Some(limit))
    }
}
