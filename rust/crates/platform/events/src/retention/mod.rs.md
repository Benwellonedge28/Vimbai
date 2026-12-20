<!-- Src Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retention module surface and declared child composition, including `archival_binding.rs`, `archive_index.rs`, `archive_manifest.rs`, `archive_segment.rs`, `archive_storage_binding.rs`, `authorised_removal.rs`, `consumer_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_gap.rs`, `retention_policy.rs`. The pinned owner design declares `src/retention/mod.rs` at line 2117.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Expose only declared child interfaces: `archival_binding.rs`, `archive_index.rs`, `archive_integrity_binding.rs`, `archive_manifest.rs`, `archive_retrieval.rs`, `archive_segment.rs`, `archive_storage_binding.rs`, `archive_verification.rs`, `authorised_removal.rs`, `consumer_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_gap.rs`, `retention_policy.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `archival_binding.rs`, `archive_index.rs`, `archive_manifest.rs`, `archive_segment.rs`, `archive_storage_binding.rs`, `authorised_removal.rs`, `consumer_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_gap.rs`, `retention_policy.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Src Retention composition boundary
   ↓
authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible retention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted. Exercise the composition with the verified neighboring interfaces `archival_binding.rs`, `archive_index.rs`, `archive_manifest.rs`, `archive_segment.rs`, `archive_storage_binding.rs`, `authorised_removal.rs`, `consumer_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_gap.rs`, `retention_policy.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
