<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `corrupted_package.rs`, `degraded_resolution.rs`, `failure_classification.rs`, `fallback_snapshot.rs`, `interrupted_activation.rs`, `interrupted_ingestion.rs`, `invalid_release.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `source_failure.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 1724.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. Expose the mapped local interfaces: `corrupted_package.rs`, `degraded_resolution.rs`, `failure_classification.rs`, `fallback_snapshot.rs`, `interrupted_activation.rs`, `interrupted_ingestion.rs`, `invalid_release.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `source_failure.rs`. Importing the module performs no cache population, authoritative write or reference activation. Keep the previously verified interfaces `corrupted_package.rs`, `degraded_resolution.rs`, `failure_classification.rs`, `fallback_snapshot.rs`, `interrupted_activation.rs`, `interrupted_ingestion.rs`, `invalid_release.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `source_failure.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified versioned records and durable checkpoints
   ↓
Src Resilience composition boundary
   ↓
repository cutover and replay owners
~~~

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two editions have the right counts but an alias changed owner. Block cutover; resolve a lost activation receipt through original operation lookup. Exercise the composition with the verified neighboring interfaces `corrupted_package.rs`, `degraded_resolution.rs`, `failure_classification.rs`, `fallback_snapshot.rs`, `interrupted_activation.rs`, `interrupted_ingestion.rs`, `invalid_release.rs`, `provider_failure.rs`, `quarantine.rs`, `reconciliation.rs`, `source_failure.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
