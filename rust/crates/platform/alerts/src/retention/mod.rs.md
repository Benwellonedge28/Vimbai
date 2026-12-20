<!-- Src Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retention module surface and declared child composition, including `alert_archive.rs`, `archive_manifest.rs`, `archive_storage_binding.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `occurrence_archive.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `rule_revision_archive.rs`. The pinned owner design declares `src/retention/mod.rs` at line 2144.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `alert_archive.rs`, `archive_manifest.rs`, `archive_retrieval.rs`, `archive_storage_binding.rs`, `archive_verification.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `occurrence_archive.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `rule_revision_archive.rs`. Importing does not call a provider, dispatch delivery or apply effects. Keep the previously verified interfaces `alert_archive.rs`, `archive_manifest.rs`, `archive_storage_binding.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `occurrence_archive.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `rule_revision_archive.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Src Retention composition boundary
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible retention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have equal alert counts but one migration target points to another tenant. Block cutover and keep simulated metrics separate from observed events. Exercise the composition with the verified neighboring interfaces `alert_archive.rs`, `archive_manifest.rs`, `archive_storage_binding.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `occurrence_archive.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `rule_revision_archive.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
