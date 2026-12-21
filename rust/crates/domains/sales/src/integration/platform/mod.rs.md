<!-- Integration platform interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped integration platform public surface, including capability_reference.rs, document_reference.rs, event_contract.rs, identity_reference.rs, notification_contract.rs, reference_data_snapshot.rs, security_evidence.rs. The pinned owner design declares `src/integration/platform/mod.rs` at line 2101.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `capability_reference.rs`, `document_reference.rs`, `event_contract.rs`, `identity_reference.rs`, `notification_contract.rs`, `reference_data_snapshot.rs`, `security_evidence.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
Sales facts and approved neighboring authorities
   ↓
Integration platform interface boundary
   ↓
authorized domain port and response reader
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation and authoritative source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, canonical request ID, independent authority receipt type and version. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Independent recognition and settlement. Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify. For integration platform, use the following isolated fixture assertion: Import the named documented public surface for capability_reference.rs, document_reference.rs, event_contract.rs, identity_reference.rs, notification_contract.rs, reference_data_snapshot.rs, security_evidence.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
