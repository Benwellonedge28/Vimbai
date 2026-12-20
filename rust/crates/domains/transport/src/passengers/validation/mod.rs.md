<!-- Src Passengers Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `capacity_validation.rs`, `eligibility_binding.rs`, `manifest_binding.rs`, `passenger_count_validation.rs`. The pinned owner design declares `src/passengers/validation/mod.rs` at line 1049.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `capacity_validation.rs`, `eligibility_binding.rs`, `manifest_binding.rs`, `passenger_count_validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `capacity_validation.rs`, `eligibility_binding.rs`, `manifest_binding.rs`, `passenger_count_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved capacity, authorized passenger records and verified movement evidence
   ↓
Src Passengers Validation module boundary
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

**Proposed; NotRun.** Boarding is not ticket validation. For a four-person group with three qualified boarding events and one unknown scan, publish three boarded and one unresolved. Replaying one event changes no count; a separate authorized alighting for one passenger affects only their active leg. In a synthetic composition fixture, import each previously qualified child (`capacity_validation.rs`, `eligibility_binding.rs`, `manifest_binding.rs`, `passenger_count_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
