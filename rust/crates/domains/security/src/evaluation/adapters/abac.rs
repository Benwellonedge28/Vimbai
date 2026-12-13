//! Ask the platform ABAC engine to evaluate checked attributes within a budget.

use std::{collections::BTreeSet, num::NonZeroUsize};

use serde_json::{Map, Value};
use vimbai_abac::{evaluate_exact, AbacStore, Decision, EvaluationContext};

pub(in crate::evaluation) fn restrictions(
    store: &AbacStore,
    mut context: EvaluationContext,
    executor_attributes: &Map<String, Value>,
    decimal_fields: &BTreeSet<String>,
    max_decimal_digits: NonZeroUsize,
    remaining_rules: usize,
) -> Option<Decision> {
    context.attributes = executor_attributes.clone();
    evaluate_exact(
        &store.rules,
        &context,
        store.default_effect,
        decimal_fields,
        max_decimal_digits,
        remaining_rules,
    )
}
