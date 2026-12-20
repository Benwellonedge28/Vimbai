<!-- Src Projects interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `billing_request.rs`, `certification_reference.rs`, `closure.rs`, `contract_reference.rs`, `deliverable.rs`, `milestone.rs`, `milestone_acceptance.rs`, `progress_reference.rs`, `project_reference.rs`, `project_sale.rs`, `retention_reference.rs`, `scope_of_work.rs`, `variation_order.rs`. The pinned owner design declares `src/projects/mod.rs` at line 1424.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `billing_request.rs`, `certification_reference.rs`, `closure.rs`, `contract_reference.rs`, `deliverable.rs`, `milestone.rs`, `milestone_acceptance.rs`, `progress_reference.rs`, `project_reference.rs`, `project_sale.rs`, `retention_reference.rs`, `scope_of_work.rs`, `variation_order.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `billing_request.rs`, `certification_reference.rs`, `closure.rs`, `contract_reference.rs`, `deliverable.rs`, `milestone.rs`, `milestone_acceptance.rs`, `progress_reference.rs`, `project_reference.rs`, `project_sale.rs`, `retention_reference.rs`, `scope_of_work.rs`, `variation_order.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved project/contract and milestone facts
   ↓
Src Projects interface composition
   ↓
Sales billing proposals and review
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by milestone and accepted evidence version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for project/milestone/line ID, scope, accepted portions and certificate ref. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Project and warranty evidence. Deliver ten milestone units and obtain approval for eight; send billing input for eight only under qualified terms. A later warranty request for one unit is not authorized repair, replacement, credit or refund. A case closure doesn't settle it. For this module, compare closure over `billing_request.rs`, `certification_reference.rs`, `closure.rs`, `contract_reference.rs`, `deliverable.rs`, `milestone.rs`, `milestone_acceptance.rs`, `progress_reference.rs`, `project_reference.rs`, `project_sale.rs`, `retention_reference.rs`, `scope_of_work.rs`, `variation_order.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
