<!-- Agreements interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped agreements public surface, including agreement.rs, agreement_reference.rs, agreement_variation.rs, agreement_version.rs, closure.rs, commercial_terms.rs, deliverables.rs, expiry.rs, extension.rs, milestones.rs. The pinned owner design declares `src/agreements/mod.rs` at line 1125.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `agreement.rs`, `agreement_reference.rs`, `agreement_variation.rs`, `agreement_version.rs`, `closure.rs`, `commercial_terms.rs`, `deliverables.rs`, `expiry.rs`, `extension.rs`, `frameworks`, `milestones.rs`, `obligations.rs`, `parties.rs`, `quantity_commitment.rs`, `recurring`, `renewal.rs`, `service_level_reference.rs`, `suspension.rs`, `termination.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved contract and legal-party evidence
   ↓
Agreements interface boundary
   ↓
orders and commitment readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by agreement edition and occurrence ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for agreement ID/edition, obligation, approved terms and scope. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Immutable accepted commercial terms. Issue quote V1 at USD 40 and V2 at USD 45. Accept still-valid V1 under exact policy then convert once to one order. Issuing V2 alone must not reprice or convert V1. Expired or wrong-Book versions are rejected. For agreements, use the following isolated fixture assertion: Import the named documented public surface for agreement.rs, agreement_reference.rs, agreement_variation.rs, agreement_version.rs, closure.rs, commercial_terms.rs, deliverables.rs, expiry.rs, extension.rs, milestones.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
