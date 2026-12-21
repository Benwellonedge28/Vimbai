<!-- Src Synchronisation Binding interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `causal_metadata_binding.rs`, `change_package_binding.rs`, `change_record_binding.rs`, `change_set_binding.rs`, `checkpoint_binding.rs`, `conflict_evidence_binding.rs`, `cursor_binding.rs`, `reconciliation_result_binding.rs`, `replica_reference_binding.rs`, `sequence_binding.rs`, `synchronisation_representation_verification.rs`, `version_reference_binding.rs`. The pinned owner design declares `src/synchronisation_binding/mod.rs` at line 2294.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. Expose only the mapped local interfaces: `causal_metadata_binding.rs`, `change_package_binding.rs`, `change_record_binding.rs`, `change_set_binding.rs`, `checkpoint_binding.rs`, `conflict_evidence_binding.rs`, `cursor_binding.rs`, `device_reference_binding.rs`, `reconciliation_result_binding.rs`, `replica_reference_binding.rs`, `sequence_binding.rs`, `synchronisation_representation_verification.rs`, `version_reference_binding.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `causal_metadata_binding.rs`, `change_package_binding.rs`, `change_record_binding.rs`, `change_set_binding.rs`, `checkpoint_binding.rs`, `conflict_evidence_binding.rs`, `cursor_binding.rs`, `reconciliation_result_binding.rs`, `replica_reference_binding.rs`, `sequence_binding.rs`, `synchronisation_representation_verification.rs`, `version_reference_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
owned operation evidence and qualified typed response
   ↓
Src Synchronisation Binding interface composition
   ↓
request lifecycle and authorized readers
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lost reply after commit: resolve using original ID and authorized owner reference; no new posting or inferred failure from transport timeout. For this module, compare closure over `causal_metadata_binding.rs`, `change_package_binding.rs`, `change_record_binding.rs`, `change_set_binding.rs`, `checkpoint_binding.rs`, `conflict_evidence_binding.rs`, `cursor_binding.rs`, `reconciliation_result_binding.rs`, `replica_reference_binding.rs`, `sequence_binding.rs`, `synchronisation_representation_verification.rs`, `version_reference_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
