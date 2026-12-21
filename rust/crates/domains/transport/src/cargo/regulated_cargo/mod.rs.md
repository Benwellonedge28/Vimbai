<!-- Src Cargo Regulated Cargo interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `classification_binding.rs`, `compliance_evidence.rs`, `documentation_requirement.rs`. The pinned owner design declares `src/cargo/regulated_cargo/mod.rs` at line 1330.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `classification_binding.rs`, `compatibility_validation.rs`, `compliance_evidence.rs`, `documentation_requirement.rs`, `handling_requirement.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `classification_binding.rs`, `compliance_evidence.rs`, `documentation_requirement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
consignor and qualified cargo evidence owners
   ↓
Src Cargo Regulated Cargo interface composition
   ↓
shipment and custody readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, line ID and qualified revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for cargo line ID, class edition, quantity/unit, condition and accepted disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial custody. Announce ten units, collect eight and offer seven for handoff. The receiving custodian accepts six and rejects one. Keep exactly six with the new custodian and two with the original custodian; identify two uncollected. Missing matching acceptance must not move any affected unit. For this module, compare closure over `classification_binding.rs`, `compliance_evidence.rs`, `documentation_requirement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
