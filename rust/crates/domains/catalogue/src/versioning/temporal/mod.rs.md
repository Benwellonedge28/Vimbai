<!-- Src Versioning Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src versioning temporal module surface and declared child composition, including `effective_time.rs`, `future_amendment.rs`, `historical_resolution.rs`, `recorded_time.rs`, `temporal_interval.rs`. The pinned owner design declares `src/versioning/temporal/mod.rs` at line 1471.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Expose these mapped children: `effective_time.rs`, `future_amendment.rs`, `historical_resolution.rs`, `recorded_time.rs`, `temporal_interval.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `effective_time.rs`, `future_amendment.rs`, `historical_resolution.rs`, `recorded_time.rs`, `temporal_interval.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Src Versioning Temporal composition boundary
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible versioning / temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. Exercise the composition with the verified neighboring interfaces `effective_time.rs`, `future_amendment.rs`, `historical_resolution.rs`, `recorded_time.rs`, `temporal_interval.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
