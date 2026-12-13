//! Evaluate both snapshots with the authoritative evaluator at one instant.

use vimbai_store::{read::refused, StoreError};

use crate::{
    context::builder::SecurityContext,
    evaluation::{evaluate_protected, DecisionOutcome, EvaluationBudget},
    policies::registry::StoredAuthority,
    risk::assessment,
};

use super::{
    impact,
    reports::{ComparisonReport, ScenarioResult},
    scenarios::{self, Scenario, ScenarioBudget},
};

pub(crate) fn compare(
    publisher: &SecurityContext,
    current: &StoredAuthority,
    successor: &StoredAuthority,
    scenarios: &[Scenario<'_>],
    scenario_budget: ScenarioBudget,
    evaluation: EvaluationBudget,
    now_micros: i64,
) -> Result<ComparisonReport, StoreError> {
    let scenarios = scenarios::ordered(publisher, scenarios, scenario_budget)?
        .into_iter()
        .map(|(label, scenario)| {
            let evaluate = |authority: &StoredAuthority| {
                let snapshot = authority.for_context(scenario.context)?;
                let decision = evaluate_protected(
                    scenario.context,
                    scenario.request,
                    &snapshot,
                    evaluation,
                    now_micros,
                )
                .map_err(|error| refused(error.code()))?;
                Ok::<_, StoreError>(DecisionOutcome::from(&decision))
            };
            let before = evaluate(current)?;
            let after = evaluate(successor)?;
            let impact = impact::classify(&before, &after);
            let risk = assessment::compare(scenario.context, scenario.request, &before, &after);
            Ok(ScenarioResult {
                label: label.into(),
                before,
                after,
                impact,
                risk,
            })
        })
        .collect::<Result<_, StoreError>>()?;
    Ok(ComparisonReport {
        book_id: publisher.scope().book_id.clone(),
        organisation_id: publisher.organisation().id().map(str::to_owned),
        current_revision: current.revision_digest().into(),
        successor_revision: successor.revision_digest().into(),
        evaluated_at_micros: now_micros,
        scenarios,
    })
}
