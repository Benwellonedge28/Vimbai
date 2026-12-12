//! Retrieve the applicable policy set in a single scoped query.

use std::num::NonZeroUsize;

use serde_json::Value;
use vimbai_store::{BookScope, BookTextQuery, Graph, Records, StoreError};

use crate::{resource_security::policy_evaluation_cost, zero_trust::POLICY};

pub(super) fn load(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    resource: &str,
    policy_budget: Option<NonZeroUsize>,
) -> Result<Vec<Value>, StoreError> {
    let strict = policy_budget.is_some();
    let limit = policy_evaluation_cost::query_limit(policy_budget)?;
    // The filter and order run in the same statement. A collection cursor must
    // never affect the applicable policies, even when directly invoking the service.
    let policies = Records::new(graph, POLICY).list_by_text(
        scope,
        BookTextQuery {
            equals: Some(("resource", resource)),
            missing: Some("retired"),
            order_by: if strict { "id" } else { "created_at" },
            descending: false,
            after_id: None,
            limit,
        },
    )?;
    policy_evaluation_cost::require_complete(policy_budget, policies.len())?;

    Ok(policies)
}

// An authoritative provider supplies this snapshot from its consistent read.
use std::{collections::BTreeSet, net::IpAddr};
use vimbai_abac::AbacStore;
use vimbai_rbac::RbacStore;

use crate::{
    classification::{
        assignments::Assignment, model::Classification, registry::ClassificationRegistry,
    },
    context::policy_snapshot::PolicySnapshot,
    policies::inheritance::RuleLayer,
};

#[derive(Default)]
pub struct BookRule {
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub layer: RuleLayer,
    pub action: Option<String>,
    pub valid_from_seconds: Option<i64>,
    pub expires_at_seconds: Option<i64>,
    pub deny: bool,
    pub any_of_roles: BTreeSet<String>,
    pub minimum_classification: Option<Classification>,
    pub verified_addresses: BTreeSet<IpAddr>,
    pub require_mfa: bool,
    pub require_device: bool,
}

pub struct AuthoritySnapshot<'a> {
    pub organisation: Option<&'a str>,
    /// Must cover Book restrictions, classification, RBAC and ABAC revisions.
    pub revision: &'a PolicySnapshot,
    pub valid_until_unix_seconds: Option<u64>,
    pub rbac: &'a RbacStore,
    pub abac: &'a AbacStore,
    pub book_rules: &'a [BookRule],
    pub classification: Option<(&'a ClassificationRegistry, &'a Assignment)>,
}

#[derive(Clone, Copy)]
pub struct EvaluationBudget {
    pub rules: NonZeroUsize,
    pub decimal_digits: NonZeroUsize,
}
