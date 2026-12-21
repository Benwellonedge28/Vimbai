<!-- Src Revenue Protection interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `collection_discrepancy.rs`, `disputed_redemption.rs`, `entitlement_discrepancy.rs`, `invalid_ticket_evidence.rs`, `investigation_reference.rs`, `resolution_reference.rs`, `ticket_inspection.rs`. The pinned owner design declares `src/revenue_protection/mod.rs` at line 1197.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `collection_discrepancy.rs`, `disputed_redemption.rs`, `entitlement_discrepancy.rs`, `invalid_ticket_evidence.rs`, `investigation_reference.rs`, `resolution_reference.rs`, `ticket_inspection.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `collection_discrepancy.rs`, `disputed_redemption.rs`, `entitlement_discrepancy.rs`, `invalid_ticket_evidence.rs`, `investigation_reference.rs`, `resolution_reference.rs`, `ticket_inspection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified fare, eligibility and collection evidence
   ↓
Src Revenue Protection interface composition
   ↓
authorized discrepancy review
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by case, original receipt and decision revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for review ID, fare/receipt evidence references, independent finding and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Fare versus funds. A USD 30 accepted fare with a USD 5 adjustment proposal remains USD 30 until the adjustment is recognized by its owner. An accepted USD 25 charge is not payment or posting. A reconciliation input missing collection evidence is unknown, not USD 0. For this module, compare closure over `collection_discrepancy.rs`, `disputed_redemption.rs`, `entitlement_discrepancy.rs`, `invalid_ticket_evidence.rs`, `investigation_reference.rs`, `resolution_reference.rs`, `ticket_inspection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
