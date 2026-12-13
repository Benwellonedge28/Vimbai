//! Produce deterministic per-control evidence results for a scoped deployment revision.

use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};

use p256::ecdsa::VerifyingKey;
use serde::Serialize;
use serde_json::json;
use vimbai_common::hash::sha256_hex;
use vimbai_store::{read::refused, StoreError};

use crate::{
    cryptographic_policy::{
        domain_separation::DocumentPurpose, hashing_requirements::public_key_id,
        provider_requirements,
    },
    key_policy::security_domains::KeyDomain,
    policies::versioning::epoch::validate_revision,
    resource_security::budgets::ByteBudget,
};

use super::{
    evidence::{self, Observation, Outcome},
    exceptions::Exception,
    mappings::Mapping,
    requirements::Requirement,
    Control,
};

pub struct AssessmentTrust<'a> {
    pub observer_spki: &'a [u8],
    pub exception_approver_spki: &'a [u8],
    pub maximum_envelope_bytes: NonZeroUsize,
}

pub struct AssessmentPolicy {
    pub(crate) domain: KeyDomain,
    pub(crate) requirements: BTreeMap<Control, Requirement>,
    mappings: BTreeSet<Mapping>,
    observer: VerifyingKey,
    approver: VerifyingKey,
    envelope_bytes: ByteBudget,
    digest: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Supported,
    Failed,
    Missing,
    Stale,
    ExceptionActive,
}

#[derive(Debug, Serialize)]
pub struct ControlResult {
    pub control: Control,
    pub status: Status,
}

#[derive(Debug, Serialize)]
pub struct Assessment {
    pub policy_digest: String,
    pub evaluated_at: u64,
    pub controls: Vec<ControlResult>,
    pub mappings: Vec<Mapping>,
}

impl AssessmentPolicy {
    pub fn new(
        domain: KeyDomain,
        deployment_revision: &str,
        requirements: &[Requirement],
        mappings: &[Mapping],
        trust: AssessmentTrust<'_>,
    ) -> Result<Self, StoreError> {
        validate_revision(deployment_revision)?;
        let invalid = || refused("security.compliance.invalid_assessment_profile");
        let indexed: BTreeMap<_, _> = requirements.iter().map(|row| (row.control, *row)).collect();
        let canonical: BTreeSet<_> = mappings.iter().cloned().collect();
        if requirements.is_empty()
            || indexed.len() != requirements.len()
            || canonical.len() != mappings.len()
            || canonical
                .iter()
                .any(|mapping| !indexed.contains_key(&mapping.control()))
        {
            return Err(invalid());
        }
        let observer = provider_requirements::verification_key(trust.observer_spki)?;
        let approver = provider_requirements::verification_key(trust.exception_approver_spki)?;
        let observer_id = public_key_id(&observer);
        let approver_id = public_key_id(&approver);
        if observer_id == approver_id {
            return Err(refused(
                "security.compliance.independent_exception_approver_required",
            ));
        }
        let rows: Vec<_> = indexed.values().collect();
        let digest = sha256_hex(
            json!([
                "vimbai.security-assessment-policy.v1",
                domain.book_id(),
                domain.organisation_id(),
                deployment_revision,
                rows,
                &canonical,
                observer_id,
                approver_id,
                trust.maximum_envelope_bytes,
            ])
            .to_string()
            .as_bytes(),
        );
        Ok(Self {
            domain,
            requirements: indexed,
            mappings: canonical,
            observer,
            approver,
            digest,
            envelope_bytes: ByteBudget::new(trust.maximum_envelope_bytes),
        })
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Use an authoritative time and the exact evidence from the assessed deployment.
    pub fn assess(
        &self,
        observations: &[&str],
        exceptions: &[&str],
        now: u64,
    ) -> Result<Assessment, StoreError> {
        if observations.len() > self.requirements.len() || exceptions.len() > observations.len() {
            return Err(refused("security.compliance.invalid_evidence_count"));
        }
        let mut by_control = BTreeMap::new();
        for envelope in observations {
            let observation: Observation = evidence::decode(
                envelope,
                self.envelope_bytes,
                &self.observer,
                DocumentPurpose::ControlObservation,
            )?;
            observation.scope.require_policy(self)?;
            if observation.observed_at > now
                || by_control
                    .insert(observation.scope.control, observation)
                    .is_some()
            {
                return Err(refused("security.compliance.invalid_observation"));
            }
        }
        let mut accepted = BTreeSet::new();
        let mut exception_controls = BTreeSet::new();
        for envelope in exceptions {
            let exception: Exception = evidence::decode(
                envelope,
                self.envelope_bytes,
                &self.approver,
                DocumentPurpose::ControlException,
            )?;
            exception.scope.require_policy(self)?;
            let control = exception.scope.control;
            let failure = by_control
                .get(&control)
                .filter(|row| matches!(row.outcome, Outcome::Failed))
                .ok_or_else(|| {
                    refused("security.compliance.exception_requires_failed_observation")
                })?;
            if !exception_controls.insert(control) {
                return Err(refused("security.compliance.duplicate_exception"));
            }
            if exception.applies(
                &self.requirements[&control],
                &failure.scope.artifact_sha256,
                failure.observed_at,
                now,
            )? {
                accepted.insert(control);
            }
        }

        let controls = self
            .requirements
            .values()
            .map(|requirement| {
                let control = requirement.control;
                let status = match by_control.get(&control) {
                    None => Status::Missing,
                    Some(row)
                        if now - row.observed_at >= requirement.maximum_evidence_age.get() =>
                    {
                        Status::Stale
                    }
                    Some(row) if matches!(row.outcome, Outcome::Passed) => Status::Supported,
                    Some(_) if accepted.contains(&control) => Status::ExceptionActive,
                    Some(_) => Status::Failed,
                };
                ControlResult { control, status }
            })
            .collect();
        Ok(Assessment {
            policy_digest: self.digest.clone(),
            evaluated_at: now,
            controls,
            mappings: self.mappings.iter().cloned().collect(),
        })
    }
}
