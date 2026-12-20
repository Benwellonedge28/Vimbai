<!-- Src Warranties interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `claim_eligibility.rs`, `claim_request.rs`, `claim_resolution.rs`, `coverage_reference.rs`, `original_sale_reference.rs`, `refund_reference.rs`, `repair_reference.rs`, `replacement_reference.rs`, `serial_number_reference.rs`, `warranty_entitlement.rs`, `warranty_period.rs`, `warranty_reference.rs`. The pinned owner design declares `src/warranties/mod.rs` at line 1786.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `claim_eligibility.rs`, `claim_request.rs`, `claim_resolution.rs`, `coverage_reference.rs`, `original_sale_reference.rs`, `refund_reference.rs`, `repair_reference.rs`, `replacement_reference.rs`, `serial_number_reference.rs`, `warranty_entitlement.rs`, `warranty_period.rs`, `warranty_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `claim_eligibility.rs`, `claim_request.rs`, `claim_resolution.rs`, `coverage_reference.rs`, `original_sale_reference.rs`, `refund_reference.rs`, `repair_reference.rs`, `replacement_reference.rs`, `serial_number_reference.rs`, `warranty_entitlement.rs`, `warranty_period.rs`, `warranty_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified warranty policy, original sale and owner disposition
   ↓
Src Warranties interface composition
   ↓
claim intake and reconciled readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by claim and qualified decision/receipt edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for serial/line ID, approved policy dates, claimant scope and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Project and warranty evidence. Deliver ten milestone units and obtain approval for eight; send billing input for eight only under qualified terms. A later warranty request for one unit is not authorized repair, replacement, credit or refund. A case closure doesn't settle it. For this module, compare closure over `claim_eligibility.rs`, `claim_request.rs`, `claim_resolution.rs`, `coverage_reference.rs`, `original_sale_reference.rs`, `refund_reference.rs`, `repair_reference.rs`, `replacement_reference.rs`, `serial_number_reference.rs`, `warranty_entitlement.rs`, `warranty_period.rs`, `warranty_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
