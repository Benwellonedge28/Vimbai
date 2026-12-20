<!-- Src Operators interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `book_binding.rs`, `operating_authority.rs`, `operating_region.rs`, `operator.rs`, `operator_capabilities.rs`, `operator_configuration.rs`, `operator_registry.rs`, `organisation_binding.rs`. The pinned owner design declares `src/operators/mod.rs` at line 482.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `book_binding.rs`, `lifecycle`, `operating_authority.rs`, `operating_region.rs`, `operator.rs`, `operator_capabilities.rs`, `operator_configuration.rs`, `operator_registry.rs`, `organisation_binding.rs`, `relationships`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `book_binding.rs`, `operating_authority.rs`, `operating_region.rs`, `operator.rs`, `operator_capabilities.rs`, `operator_configuration.rs`, `operator_registry.rs`, `organisation_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Book and operating authority owners
   ↓
Src Operators interface composition
   ↓
operator registry and dispatch eligibility
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operator ID and effective revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operator ID, Book, lifecycle revision, authority kind and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Operator authority and Book scope. Register one operator under each of Personal, Household, Community, Hustle, Sole Trader and Company with explicit Book grants; the profile alone must confer none. Attempt activation with an expired operating-right record, then provide a qualified current record. Activation must be rejected first; repeat grant lookup at historical dates without restoring revoked access. For this module, compare closure over `book_binding.rs`, `operating_authority.rs`, `operating_region.rs`, `operator.rs`, `operator_capabilities.rs`, `operator_configuration.rs`, `operator_registry.rs`, `organisation_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
