<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `concurrency_verification.rs`, `concurrent_import.rs`, `conditional_mutation.rs`, `expected_revision.rs`, `merge_conflict.rs`, `price_snapshot_consistency.rs`, `publication_consistency.rs`, `revision_conflict.rs`, `transaction_binding.rs`, `uniqueness_guard.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 1814.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Expose these mapped children: `concurrency_verification.rs`, `concurrent_import.rs`, `conditional_mutation.rs`, `expected_revision.rs`, `merge_conflict.rs`, `price_snapshot_consistency.rs`, `publication_consistency.rs`, `revision_conflict.rs`, `transaction_binding.rs`, `uniqueness_guard.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `concurrency_verification.rs`, `concurrent_import.rs`, `conditional_mutation.rs`, `expected_revision.rs`, `merge_conflict.rs`, `price_snapshot_consistency.rs`, `publication_consistency.rs`, `revision_conflict.rs`, `transaction_binding.rs`, `uniqueness_guard.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Src Concurrency composition boundary
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. Exercise the composition with the verified neighboring interfaces `concurrency_verification.rs`, `concurrent_import.rs`, `conditional_mutation.rs`, `expected_revision.rs`, `merge_conflict.rs`, `price_snapshot_consistency.rs`, `publication_consistency.rs`, `revision_conflict.rs`, `transaction_binding.rs`, `uniqueness_guard.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
