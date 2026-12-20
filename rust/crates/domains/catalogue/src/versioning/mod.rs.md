<!-- Src Versioning composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `revision_comparison.rs`, `revision_history.rs`, `revision_metadata.rs`, `revision_parent.rs`, `revision_snapshot.rs`, `version_identity.rs`. The pinned owner design declares `src/versioning/mod.rs` at line 1462.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Expose these mapped children: `revision_comparison.rs`, `revision_history.rs`, `revision_metadata.rs`, `revision_parent.rs`, `revision_snapshot.rs`, `temporal/`, `verification/`, `version_identity.rs`. Module load is inert and cannot alter stock, offer or approval. Preserve child authority for `revision_comparison.rs`, `revision_history.rs`, `revision_metadata.rs`, `revision_parent.rs`, `revision_snapshot.rs`, `version_identity.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Src Versioning composition contract
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible versioning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. Independently exercise the boundary with `revision_comparison.rs`, `revision_history.rs`, `revision_metadata.rs`, `revision_parent.rs`, `revision_snapshot.rs`, `version_identity.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
