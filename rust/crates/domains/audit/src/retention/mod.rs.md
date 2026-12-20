<!-- Src Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retention module surface and declared child composition, including `archive_reference.rs`, `disposition_approval.rs`, `disposition_evidence.rs`, `disposition_request.rs`, `hold_activation.rs`, `hold_conflict.rs`, `hold_enforcement_contract.rs`, `hold_evidence.rs`, `hold_release.rs`, `hold_scope.rs`, `legal_hold_reference.rs`, `retention_classification.rs`, `retention_expiry.rs`, `retention_period.rs`, `retention_policy.rs`, `retention_requirement_reference.rs`, `retention_start_event.rs`. The pinned owner design declares `src/retention/mod.rs` at line 2952.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Expose only the mapped child interfaces from this root: `archive_reference.rs`, `disposition_approval.rs`, `disposition_evidence.rs`, `disposition_request.rs`, `hold_activation.rs`, `hold_authority.rs`, `hold_conflict.rs`, `hold_enforcement_contract.rs`, `hold_evidence.rs`, `hold_release.rs`, `hold_scope.rs`, `legal_hold_reference.rs`, `retention_classification.rs`, `retention_expiry.rs`, `retention_period.rs`, `retention_policy.rs`, `retention_requirement_reference.rs`, `retention_start_event.rs`. Importing them does not create an engagement or grant authority. Keep the previously verified interfaces `archive_reference.rs`, `disposition_approval.rs`, `disposition_evidence.rs`, `disposition_request.rs`, `hold_activation.rs`, `hold_conflict.rs`, `hold_enforcement_contract.rs`, `hold_evidence.rs`, `hold_release.rs`, `hold_scope.rs`, `legal_hold_reference.rs`, `retention_classification.rs`, `retention_expiry.rs`, `retention_period.rs`, `retention_policy.rs`, `retention_requirement_reference.rs`, `retention_start_event.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
current scoped authorization and protected evidence
   ↓
Src Retention composition boundary
   ↓
authorized evidence reader, importer or case reviewer
~~~

# Scalability

No semantic limit is imposed on eligible retention module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `DisclosureDenied`, `AuthorityRevoked`, `RetentionHeld`, `ManifestIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records. Exercise the composition with the verified neighboring interfaces `archive_reference.rs`, `disposition_approval.rs`, `disposition_evidence.rs`, `disposition_request.rs`, `hold_activation.rs`, `hold_conflict.rs`, `hold_enforcement_contract.rs`, `hold_evidence.rs`, `hold_release.rs`, `hold_scope.rs`, `legal_hold_reference.rs`, `retention_classification.rs`, `retention_expiry.rs`, `retention_period.rs`, `retention_policy.rs`, `retention_requirement_reference.rs`, `retention_start_event.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
