//! Results read at different cuts are not merged.

use crate::foundation::ServiceError;
use crate::queries::result::QueryResult;

pub fn merge(one: QueryResult, two: QueryResult) -> Result<QueryResult, ServiceError> {
    if one.cut != two.cut {
        return Err(ServiceError::IncompatibleCut);
    }
    let mut rows = one.rows;
    rows.extend(two.rows);
    rows.sort_by_key(|row| row.key());
    rows.dedup_by(|one, two| one.key() == two.key());
    Ok(QueryResult {
        cut: one.cut,
        rows,
        coverage: one.coverage.min_with(&two.coverage),
    })
}

trait Lesser {
    fn min_with(&self, other: &Self) -> Self;
}

impl Lesser for crate::foundation::completeness::Completeness {
    fn min_with(&self, other: &Self) -> Self {
        use crate::foundation::completeness::Completeness::*;
        match (self, other) {
            (Complete, Complete) => Complete,
            (Unknown, _) | (_, Unknown) => Unknown,
            _ => Partial,
        }
    }
}
