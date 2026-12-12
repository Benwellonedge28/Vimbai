//! Admit labelled, executor-constructed scenarios for a single Book.

use std::{collections::BTreeMap, num::NonZeroUsize};

use vimbai_store::{read::refused, StoreError};

use crate::{
    context::builder::SecurityContext, evaluation::ProtectedRequest,
    foundation::validation::identifier, policies::scope,
};

pub struct Scenario<'a> {
    /// A label suitable for inclusion in the report. Do not use private financial data.
    pub label: &'a str,
    pub context: &'a SecurityContext,
    pub request: &'a ProtectedRequest<'a>,
}

#[derive(Clone, Copy)]
pub struct ScenarioBudget {
    pub max_scenarios: NonZeroUsize,
    pub max_command_and_label_bytes: NonZeroUsize,
}

pub(super) fn ordered<'s, 'a>(
    publisher: &SecurityContext,
    scenarios: &'s [Scenario<'a>],
    budget: ScenarioBudget,
) -> Result<BTreeMap<&'a str, &'s Scenario<'a>>, StoreError> {
    if scenarios.is_empty() || scenarios.len() > budget.max_scenarios.get() {
        return Err(refused("security.policy.scenario_count_outside_budget"));
    }
    let mut remaining = budget.max_command_and_label_bytes.get();
    let mut ordered = BTreeMap::new();
    for scenario in scenarios {
        remaining = remaining
            .checked_sub(scenario.label.len())
            .and_then(|bytes| bytes.checked_sub(scenario.request.canonical_command.len()))
            .ok_or_else(|| refused("security.policy.scenario_input_budget_exhausted"))?;
        identifier(scenario.label).map_err(|error| refused(error.code()))?;
        scope::require_book(
            scenario.context,
            &publisher.scope().book_id,
            publisher.organisation().id(),
        )?;
        if scenario.request.resource.book_id() != publisher.scope().book_id.as_str() {
            return Err(StoreError::Forbidden(
                "security.policy.scenario_scope_mismatch".into(),
            ));
        }
        if ordered.insert(scenario.label, scenario).is_some() {
            return Err(refused("security.policy.duplicate_scenario_label"));
        }
    }
    Ok(ordered)
}
