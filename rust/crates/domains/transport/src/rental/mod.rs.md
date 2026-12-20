<!-- Src Rental interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `rental_assignment.rs`, `rental_completion.rs`, `rental_condition_report.rs`, `rental_contract_reference.rs`, `rental_damage.rs`, `rental_extension.rs`, `rental_handover.rs`, `rental_request.rs`, `rental_resource_reference.rs`, `rental_return.rs`, `rental_usage.rs`, `reservation_binding.rs`. The pinned owner design declares `src/rental/mod.rs` at line 1809.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `rental_assignment.rs`, `rental_completion.rs`, `rental_condition_report.rs`, `rental_contract_reference.rs`, `rental_damage.rs`, `rental_extension.rs`, `rental_handover.rs`, `rental_request.rs`, `rental_resource_reference.rs`, `rental_return.rs`, `rental_usage.rs`, `reservation_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `rental_assignment.rs`, `rental_completion.rs`, `rental_condition_report.rs`, `rental_contract_reference.rs`, `rental_damage.rs`, `rental_extension.rs`, `rental_handover.rs`, `rental_request.rs`, `rental_resource_reference.rs`, `rental_return.rs`, `rental_usage.rs`, `reservation_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved rental agreements, owned resource and receipt evidence
   ↓
Src Rental interface composition
   ↓
reservation and returns readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by rental ID, effective bounds and accepted disposition revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for rental and asset ID, period, allocation, condition and receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Assignment to closure. A carrier accepts seven of ten requested units and provides competent proof for five. Keep two accepted but unfulfilled and three not accepted. For rental return or charter completion, retain earlier condition/usage evidence and recognize no payment from the status. For this module, compare closure over `rental_assignment.rs`, `rental_completion.rs`, `rental_condition_report.rs`, `rental_contract_reference.rs`, `rental_damage.rs`, `rental_extension.rs`, `rental_handover.rs`, `rental_request.rs`, `rental_resource_reference.rs`, `rental_return.rs`, `rental_usage.rs`, `reservation_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
