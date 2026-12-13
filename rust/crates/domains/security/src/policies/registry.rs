//! Decode one coherent Book authority snapshot into the existing platform stores.

use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
    num::NonZeroUsize,
};

use serde::Deserialize;
use serde_json::Value;
use vimbai_abac::{AbacStore, Effect, Rule};
use vimbai_rbac::{Assignment as RoleAssignment, RbacStore, Role};
use vimbai_store::{read::refused, StoreError};

use crate::{
    book_security::inheritance as book_inheritance,
    classification::{
        assignments::Assignment,
        clearance::Clearance,
        compartments::Compartment,
        model::{Classification, Definition},
        registry::ClassificationRegistry,
    },
    context::{builder::SecurityContext, policy_snapshot::PolicySnapshot},
    cryptographic_policy::{assurance_levels::KeyUse, domain_separation::DocumentPurpose},
    evaluation::{authority_namespace, AuthoritySnapshot, BookRule},
    foundation::validation::identifier,
    key_policy::{
        provider_requirements::{KeyDeadlines, PublicationTrust},
        security_domains::KeyDomain,
    },
    obligations::approval::{ApprovalPolicy, ApprovalPolicyDocument},
    quarantine::Containment,
    transaction_security::commit::policy_epoch::{
        JournalDelegationDocument, JournalDelegationPolicy,
    },
};

use super::{
    inheritance::{organisation::OrganisationRestrictions, resource, restrictions, RuleLayer},
    lifecycle::suspension::{self, Transition},
    scope,
    versioning::epoch::{of_payload, validate_revision},
};

/// A separate signature purpose from policy proposal approval receipts.
pub const AUTHORITY_DOCUMENT_KIND: &str = DocumentPurpose::BookPublication.kind();

#[derive(Clone, Copy)]
pub struct SnapshotBudget {
    pub envelope_bytes: NonZeroUsize,
    pub records: NonZeroUsize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    kind: String,
    book_id: String,
    organisation_id: Option<String>,
    publisher_id: String,
    previous_revision: Option<String>,
    lifecycle: Option<Transition>,
    effective_at: u64,
    expires_at: u64,
    roles: Vec<Role>,
    role_assignments: Vec<RoleAssignment>,
    attribute_default: Effect,
    attribute_rules: Vec<Rule>,
    book_rules: Vec<BookRuleDocument>,
    organisation_restrictions: Option<OrganisationRestrictions<BookRuleDocument>>,
    classification: Option<ClassificationDocument>,
    journal_approval: Option<ApprovalPolicyDocument>,
    journal_delegation: Option<JournalDelegationDocument>,
    #[serde(default)]
    containment: Containment,
    #[serde(default)]
    external_sharing: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BookRuleDocument {
    resource_type: String,
    resource_id: Option<String>,
    action: Option<String>,
    valid_from_seconds: Option<i64>,
    expires_at_seconds: Option<i64>,
    deny: bool,
    any_of_roles: BTreeSet<String>,
    minimum_classification: Option<ClassificationRequirement>,
    verified_addresses: BTreeSet<IpAddr>,
    require_mfa: bool,
    require_device: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClassificationDocument {
    version: String,
    levels: Vec<LevelDocument>,
    compartments: BTreeSet<String>,
    assignments: Vec<ClearanceDocument>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LevelDocument {
    label: String,
    rank: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClearanceDocument {
    subject_id: String,
    clearance: ClassificationRequirement,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClassificationRequirement {
    label: String,
    compartments: BTreeSet<String>,
}

pub struct StoredAuthority {
    book_id: String,
    organisation: Option<String>,
    pub(crate) publisher_id: String,
    pub(crate) previous_revision: Option<String>,
    pub(crate) expires_at: u64,
    pub(crate) publication_deadline: Option<u64>,
    pub(crate) revision_digest: String,
    envelope_digest: String,
    pub(crate) configuration_digest: String,
    pub(crate) delegation_digest: String,
    pub(crate) transition: Option<Transition>,
    revision: PolicySnapshot,
    rbac: RbacStore,
    abac: AbacStore,
    book_rules: Vec<BookRule>,
    classification: Option<ClassificationRegistry>,
    clearances: BTreeMap<String, Assignment>,
    journal_approval: Option<ApprovalPolicy>,
    pub(crate) journal_delegation: Option<JournalDelegationPolicy>,
    pub(crate) containment: Containment,
    pub(crate) external_sharing: bool,
}

impl StoredAuthority {
    pub fn revision_digest(&self) -> &str {
        &self.revision_digest
    }

    pub(crate) fn envelope_digest(&self) -> &str {
        &self.envelope_digest
    }

    pub(crate) fn journal_approval(&self) -> Option<&ApprovalPolicy> {
        self.journal_approval.as_ref()
    }

    pub(crate) fn reviewer_may_approve(&self, reviewer: &str, now: i64) -> bool {
        self.role_permits(reviewer, "journal:approve", now)
    }

    pub(crate) fn role_permits(&self, actor: &str, permission: &str, now: i64) -> bool {
        if self.containment.require_actor(actor).is_err() {
            return false;
        }
        let namespace = authority_namespace(&self.book_id, self.organisation.as_deref());
        self.rbac
            .check_scoped(actor, namespace.as_ref(), permission, now)
            .is_some_and(|decision| decision.allowed)
    }

    pub(crate) fn assignment_changes(&self, actor: &str) -> impl Iterator<Item = i64> {
        let namespace = authority_namespace(&self.book_id, self.organisation.as_deref());
        self.rbac
            .roles_for_user(actor, Some(namespace.as_ref()), 0, true)
            .into_iter()
            .flat_map(|row| [row.assigned_at_micros, row.expires_at_micros])
            .filter(|timestamp| *timestamp != 0)
    }

    pub(crate) fn changing_at(&self, context: &SecurityContext) -> impl Iterator<Item = i64> + '_ {
        let rule_changes = self
            .book_rules
            .iter()
            .flat_map(restrictions::transition_micros);
        self.assignment_changes(context.actor().id())
            .chain(rule_changes)
    }

    /// Resolve classification against the authenticated actor for this exact scope.
    pub fn for_context(
        &self,
        context: &SecurityContext,
    ) -> Result<AuthoritySnapshot<'_>, StoreError> {
        self.require_scope(context)?;
        self.containment.require_context(context)?;
        suspension::require_active(self.transition.as_ref())?;
        Ok(AuthoritySnapshot {
            organisation: self.organisation.as_deref(),
            revision: &self.revision,
            valid_until_unix_seconds: Some(self.expires_at),
            rbac: &self.rbac,
            abac: &self.abac,
            book_rules: &self.book_rules,
            classification: self
                .classification
                .as_ref()
                .zip(self.clearances.get(context.actor().id())),
        })
    }

    pub(crate) fn require_scope(&self, context: &SecurityContext) -> Result<(), StoreError> {
        scope::require_book(context, &self.book_id, self.organisation.as_deref())
    }
}

pub(crate) fn decode(
    signed_envelope: &str,
    trust: PublicationTrust<'_>,
    budget: SnapshotBudget,
    now: u64,
    operation: KeyUse,
) -> Result<StoredAuthority, StoreError> {
    let (document, revision_digest, deadlines, configuration_digest, delegation_digest) =
        verified_document(signed_envelope, trust, budget, now, operation)?;
    if document.kind != AUTHORITY_DOCUMENT_KIND
        || document.effective_at > now
        || document.expires_at <= now
        || document.effective_at >= document.expires_at
        || document.book_rules.is_empty()
    {
        return Err(malformed());
    }
    for id in [&document.book_id, &document.publisher_id]
        .into_iter()
        .chain(document.organisation_id.as_ref())
    {
        identifier(id).map_err(|_| malformed())?;
    }
    if let Some(previous) = &document.previous_revision {
        validate_revision(previous)?;
    }
    if let Some(transition) = &document.lifecycle {
        transition.validate()?;
    }
    let classification_sizes = document
        .classification
        .as_ref()
        .map(|data| {
            [
                data.levels.len(),
                data.compartments.len(),
                data.assignments.len(),
            ]
        })
        .unwrap_or_default();
    let delegation_sizes = document
        .journal_delegation
        .as_ref()
        .map(JournalDelegationDocument::records)
        .unwrap_or_default();
    let inherited_count = document
        .organisation_restrictions
        .as_ref()
        .map_or(0, |inherited| inherited.rules.len());
    let records = [
        document.roles.len(),
        document.role_assignments.len(),
        document.attribute_rules.len(),
        document.book_rules.len(),
        inherited_count,
    ]
    .into_iter()
    .chain(classification_sizes)
    .chain(delegation_sizes)
    .chain(document.containment.counts())
    .try_fold(0usize, usize::checked_add)
    .ok_or_else(malformed)?;
    let available = budget
        .records
        .get()
        .checked_sub(records)
        .and_then(|remaining| {
            crate::resource_security::relationship_traversal_cost::charge_role_contents(
                remaining,
                &document.roles,
            )
        });
    if available.is_none() {
        return Err(refused("authority snapshot exceeds its record budget"));
    }

    document
        .containment
        .validate(document.organisation_id.as_deref())?;
    let expires_at = deadlines
        .verification
        .map_or(document.expires_at, |until| document.expires_at.min(until));
    let journal_delegation = document
        .journal_delegation
        .map(|policy| {
            let domain =
                KeyDomain::new(document.book_id.clone(), document.organisation_id.clone())?;
            policy.compile(
                domain,
                &revision_digest,
                document.effective_at,
                expires_at,
                trust,
            )
        })
        .transpose()?;
    let journal_approval = document
        .journal_approval
        .map(|policy| policy.verify(trust))
        .transpose()?;
    let revision =
        PolicySnapshot::from_authority(document.book_id.clone(), revision_digest.clone())
            .map_err(|_| malformed())?;
    let namespace = authority_namespace(&document.book_id, document.organisation_id.as_deref());
    let rbac = roles(&namespace, document.roles, document.role_assignments)?;
    let abac = attribute_rules(
        &namespace,
        document.attribute_default,
        document.attribute_rules,
    )?;
    let (classification, clearances) =
        build_classification(&document.book_id, document.classification)?;
    let book_rules = book_inheritance::assemble(
        document.book_rules,
        document.organisation_restrictions,
        document.organisation_id.as_deref(),
        |rule, layer| compile_rule(rule, layer, classification.as_ref()),
    )?;
    Ok(StoredAuthority {
        book_id: document.book_id,
        organisation: document.organisation_id,
        publisher_id: document.publisher_id,
        previous_revision: document.previous_revision,
        expires_at,
        publication_deadline: deadlines.publication,
        envelope_digest: vimbai_common::hash::sha256_hex(signed_envelope.as_bytes()),
        revision_digest,
        configuration_digest,
        delegation_digest,
        transition: document.lifecycle,
        revision,
        rbac,
        abac,
        book_rules,
        classification,
        clearances,
        journal_approval,
        journal_delegation,
        containment: document.containment,
        external_sharing: document.external_sharing,
    })
}

fn verified_document(
    signed_envelope: &str,
    trust: PublicationTrust<'_>,
    budget: SnapshotBudget,
    now: u64,
    operation: KeyUse,
) -> Result<(Document, String, KeyDeadlines, String, String), StoreError> {
    if !crate::resource_security::budgets::ByteBudget::new(budget.envelope_bytes)
        .contains(signed_envelope.len())
    {
        return Err(refused("authority snapshot exceeds its byte budget"));
    }
    let envelope: Value = serde_json::from_str(signed_envelope).map_err(|_| malformed())?;
    let deadlines = trust.verify(&envelope, now, operation)?;
    let payload = envelope["payload"].as_str().ok_or_else(malformed)?;
    let document: Document = serde_json::from_str(payload).map_err(|_| malformed())?;
    let mut configuration: serde_json::Map<String, Value> =
        serde_json::from_str(payload).map_err(|_| malformed())?;
    for header in [
        "publisher_id",
        "previous_revision",
        "effective_at",
        "expires_at",
        "lifecycle",
    ] {
        configuration.remove(header);
    }
    let mut configuration = Value::Object(configuration);
    configuration.sort_all_objects();
    let delegation = serde_json::to_vec(
        &configuration
            .get("journal_delegation")
            .filter(|value| !value.is_null()),
    )
    .map_err(|_| malformed())?;
    let configuration = serde_json::to_vec(&configuration).map_err(|_| malformed())?;
    Ok((
        document,
        of_payload(payload),
        deadlines,
        vimbai_common::hash::sha256_hex(&configuration),
        vimbai_common::hash::sha256_hex(&delegation),
    ))
}

pub(crate) struct HistoricalAuthority {
    pub(crate) containment: Containment,
    pub(crate) external_sharing: bool,
    pub(crate) transition: Option<Transition>,
    pub(crate) previous_revision: Option<String>,
    pub(crate) configuration_digest: String,
    pub(crate) delegation_digest: String,
}

pub(crate) fn verify_previous(
    signed_envelope: &str,
    trust: PublicationTrust<'_>,
    budget: SnapshotBudget,
    context: &SecurityContext,
    revision: &str,
    now: u64,
) -> Result<HistoricalAuthority, StoreError> {
    let (document, digest, _, configuration_digest, delegation_digest) =
        verified_document(signed_envelope, trust, budget, now, KeyUse::VerifyPinned)?;
    if digest != revision
        || document.book_id != context.scope().book_id
        || context.organisation().id() != document.organisation_id.as_deref()
    {
        return Err(malformed());
    }
    if let Some(transition) = &document.lifecycle {
        transition.validate()?;
    }
    if let Some(previous) = &document.previous_revision {
        validate_revision(previous)?;
    }
    Ok(HistoricalAuthority {
        transition: document.lifecycle,
        previous_revision: document.previous_revision,
        configuration_digest,
        delegation_digest,
        containment: document.containment,
        external_sharing: document.external_sharing,
    })
}

fn roles(
    organisation: &str,
    roles: Vec<Role>,
    mut assignments: Vec<RoleAssignment>,
) -> Result<RbacStore, StoreError> {
    let mut rbac = RbacStore::new();
    let mut role_ids = BTreeSet::new();
    for role in roles {
        if role.organization_id != organisation || !role_ids.insert(role.id.clone()) {
            return Err(malformed());
        }
        identifier(&role.id).map_err(|_| malformed())?;
        rbac.create_role(role).map_err(|_| malformed())?;
    }
    if !rbac
        .roles
        .has_scoped_hierarchy(role_ids.iter().map(String::as_str), organisation)
    {
        return Err(malformed());
    }
    let mut assignment_ids = BTreeSet::new();
    assignments.sort_by_key(|assignment| assignment.assigned_at_micros);
    for assignment in assignments {
        for id in [&assignment.id, &assignment.user_id, &assignment.assigned_by] {
            identifier(id).map_err(|_| malformed())?;
        }
        if assignment.organization_id != organisation
            || !assignment_ids.insert(assignment.id.clone())
            || (assignment.expires_at_micros != 0
                && assignment.expires_at_micros <= assignment.assigned_at_micros)
        {
            return Err(malformed());
        }
        rbac.assign(
            &assignment.id,
            &assignment.user_id,
            organisation,
            &assignment.role_id,
            &assignment.assigned_by,
            assignment.assigned_at_micros,
            assignment.expires_at_micros,
        )
        .map_err(|_| malformed())?;
    }
    Ok(rbac)
}

fn attribute_rules(
    organisation: &str,
    default: Effect,
    rules: Vec<Rule>,
) -> Result<AbacStore, StoreError> {
    if !matches!(default, Effect::Allow | Effect::Deny) {
        return Err(malformed());
    }
    let mut store = AbacStore::new().with_default_effect(default);
    for rule in rules {
        if rule.organization_id != organisation || store.rules.get(&rule.id).is_some() {
            return Err(malformed());
        }
        identifier(&rule.id).map_err(|_| malformed())?;
        store.add_rule(rule).map_err(|_| malformed())?;
    }
    Ok(store)
}

fn build_classification(
    book: &str,
    data: Option<ClassificationDocument>,
) -> Result<(Option<ClassificationRegistry>, BTreeMap<String, Assignment>), StoreError> {
    let mut assignments = BTreeMap::new();
    let Some(data) = data else {
        return Ok((None, assignments));
    };
    let registry = ClassificationRegistry::new(
        data.version,
        data.levels.into_iter().map(|level| Definition {
            label: level.label,
            rank: level.rank,
        }),
        compartments(data.compartments)?,
    )?;
    for row in data.assignments {
        let clearance = Clearance::new(&registry, classify(row.clearance, &registry)?)?;
        let assignment = Assignment::new(book.to_owned(), row.subject_id.clone(), clearance)?;
        if assignments.insert(row.subject_id, assignment).is_some() {
            return Err(malformed());
        }
    }
    Ok((Some(registry), assignments))
}

fn compile_rule(
    raw: BookRuleDocument,
    layer: RuleLayer,
    registry: Option<&ClassificationRegistry>,
) -> Result<BookRule, StoreError> {
    for name in std::iter::once(&raw.resource_type).chain(raw.action.as_ref()) {
        identifier(name).map_err(|_| malformed())?;
        if name.contains('*') || name.contains(':') {
            return Err(malformed());
        }
    }
    if raw
        .valid_from_seconds
        .zip(raw.expires_at_seconds)
        .is_some_and(|(from, until)| from >= until)
    {
        return Err(malformed());
    }
    resource::validate_target(raw.resource_id.as_deref())?;
    let classification = raw
        .minimum_classification
        .map(|required| classify(required, registry.ok_or_else(malformed)?))
        .transpose()?;
    Ok(BookRule {
        resource_type: raw.resource_type,
        resource_id: raw.resource_id,
        layer,
        action: raw.action,
        valid_from_seconds: raw.valid_from_seconds,
        expires_at_seconds: raw.expires_at_seconds,
        deny: raw.deny,
        any_of_roles: raw.any_of_roles,
        minimum_classification: classification,
        verified_addresses: raw.verified_addresses,
        require_mfa: raw.require_mfa,
        require_device: raw.require_device,
    })
}

fn classify(
    data: ClassificationRequirement,
    registry: &ClassificationRegistry,
) -> Result<Classification, StoreError> {
    let classification = Classification {
        registry_version: registry.version().to_owned(),
        label: data.label,
        compartments: compartments(data.compartments)?,
    };
    registry.validate(&classification)?;
    Ok(classification)
}

fn compartments(values: BTreeSet<String>) -> Result<BTreeSet<Compartment>, StoreError> {
    values.into_iter().map(Compartment::new).collect()
}

fn malformed() -> StoreError {
    refused("invalid signed authority snapshot")
}
