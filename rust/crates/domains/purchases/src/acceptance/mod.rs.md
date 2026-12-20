<!-- Src Acceptance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_evidence.rs`, `acceptance_requirement.rs`, `acceptance_revision.rs`, `conditional_acceptance.rs`, `goods_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `validation.rs`, `works_acceptance.rs`. The pinned owner design declares `src/acceptance/mod.rs` at line 1429.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acceptance_evidence.rs`, `acceptance_requirement.rs`, `acceptance_revision.rs`, `conditional_acceptance.rs`, `goods_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `validation.rs`, `works_acceptance.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acceptance_evidence.rs`, `acceptance_requirement.rs`, `acceptance_revision.rs`, `conditional_acceptance.rs`, `goods_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `validation.rs`, `works_acceptance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified buyer acceptance and inspection evidence
   ↓
Src Acceptance interface composition
   ↓
purchase, match and billing readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line ID and accepted receipt version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for line, acceptance status, exact units and authoritative proof. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial receipt and independent quality. Order 12 units, supplier dispatches 10 and warehouse records 10; inspection accepts 9 and holds 1. Show 9 accepted and 3 remaining authorized acceptance with 1 of them received but held. Supplier dispatch and warehouse quantity do not grant payable status. Replay does not increase counts. For this module, compare closure over `acceptance_evidence.rs`, `acceptance_requirement.rs`, `acceptance_revision.rs`, `conditional_acceptance.rs`, `goods_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `validation.rs`, `works_acceptance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
