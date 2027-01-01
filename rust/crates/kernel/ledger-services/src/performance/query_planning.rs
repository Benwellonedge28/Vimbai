//! Plans compared only for the same selection; a cheaper plan that selects differently is not a plan for this query.

use crate::queries::query_plan::Plan;

pub fn equivalent(one: &Plan, two: &Plan) -> bool {
    one.filters == two.filters
}
