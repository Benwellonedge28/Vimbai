<!-- Synchronisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the synchronisation module public surface, including acknowledgement.rs, authority_revalidation.rs, conflict_classification.rs, conflict_resolution.rs, dependency_order.rs, duplicate_detection.rs, operation_manifest.rs, pending_operations.rs. The pinned owner design declares `src/synchronisation/mod.rs` at line 2432.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `acknowledgement.rs`, `authority_revalidation.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_order.rs`, `duplicate_detection.rs`, `federation`, `operation_manifest.rs`, `pending_operations.rs`, `reconciliation.rs`, `revision_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized snapshots, original provisional operations and receipts
   ↓
Synchronisation
   ↓
qualified Sales state writer and offline client
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by dependency order plus committed owner sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for source, operation ID, revision, writer scope and independent outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Offline save and current authority. Capture authorized provisional sale then revoke device before reconnect. Sync acceptance does not permit protected mutation. Preserve eligible local history without counting sale as posted; compare fresh owner result under original operation on authorized replay. For synchronisation, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for acknowledgement.rs, authority_revalidation.rs, conflict_classification.rs, conflict_resolution.rs, dependency_order.rs, duplicate_detection.rs, operation_manifest.rs, pending_operations.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
