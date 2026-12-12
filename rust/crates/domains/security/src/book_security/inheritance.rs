//! Assemble direct Book rules and scoped organisation restrictions for the evaluator.

use vimbai_store::StoreError;

use crate::{
    evaluation::BookRule,
    policies::inheritance::{organisation::OrganisationRestrictions, RuleLayer},
};

pub(crate) fn assemble<R>(
    own: Vec<R>,
    inherited: Option<OrganisationRestrictions<R>>,
    organisation: Option<&str>,
    mut compile: impl FnMut(R, RuleLayer) -> Result<BookRule, StoreError>,
) -> Result<Vec<BookRule>, StoreError> {
    if let Some(inherited) = &inherited {
        inherited.check_owner(organisation)?;
    }
    own.into_iter()
        .map(|rule| (rule, RuleLayer::Book))
        .chain(
            inherited
                .into_iter()
                .flat_map(|layer| layer.rules)
                .map(|rule| (rule, RuleLayer::OrganisationRestriction)),
        )
        .map(|(rule, layer)| compile(rule, layer))
        .collect()
}
