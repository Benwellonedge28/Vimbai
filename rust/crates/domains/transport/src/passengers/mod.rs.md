<!-- Src Passengers interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `anonymous_passenger_record.rs`, `passenger_category.rs`, `passenger_count.rs`, `passenger_group.rs`, `passenger_reference.rs`, `validation/mod.rs`. The pinned owner design declares `src/passengers/mod.rs` at line 1026.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `anonymous_passenger_record.rs`, `assistance`, `movement`, `passenger_category.rs`, `passenger_count.rs`, `passenger_group.rs`, `passenger_reference.rs`, `validation`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `anonymous_passenger_record.rs`, `passenger_category.rs`, `passenger_count.rs`, `passenger_group.rs`, `passenger_reference.rs`, `validation/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved capacity, authorized passenger records and verified movement evidence
   ↓
Src Passengers interface composition
   ↓
passenger and manifest readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg occurrence, qualified event ID and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for leg ID, passenger handle, occurrence, quantity, movement kind and evidence status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Boarding is not ticket validation. For a four-person group with three qualified boarding events and one unknown scan, publish three boarded and one unresolved. Replaying one event changes no count; a separate authorized alighting for one passenger affects only their active leg. For this module, compare closure over `anonymous_passenger_record.rs`, `passenger_category.rs`, `passenger_count.rs`, `passenger_group.rs`, `passenger_reference.rs`, `validation/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
