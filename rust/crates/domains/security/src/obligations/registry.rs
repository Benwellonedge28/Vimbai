//! Consume the existing ABAC obligation vocabulary without granting unknown effects.

use vimbai_abac::Effect;

use super::model::Obligation;

pub(crate) fn parse(values: &[String]) -> Option<Vec<Obligation>> {
    let mut parsed = values
        .iter()
        .map(|value| match Effect::parse(value)? {
            Effect::Warn => Some(Obligation::Warning),
            Effect::RequireApproval => Some(Obligation::Approval),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    parsed.sort_unstable();
    parsed.dedup();
    Some(parsed)
}
