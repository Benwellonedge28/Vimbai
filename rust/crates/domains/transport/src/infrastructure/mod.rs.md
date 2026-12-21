<!-- Src Infrastructure interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `exemption_reference.rs`, `facility_binding.rs`, `infrastructure_assignment.rs`, `infrastructure_availability.rs`, `infrastructure_capacity.rs`, `infrastructure_reference.rs`, `infrastructure_restriction.rs`, `infrastructure_usage.rs`, `toll_charge_reference.rs`, `toll_location_reference.rs`, `toll_receipt_reference.rs`, `toll_reconciliation.rs`, `toll_usage_observation.rs`. The pinned owner design declares `src/infrastructure/mod.rs` at line 1953.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `exemption_reference.rs`, `facility_binding.rs`, `infrastructure_assignment.rs`, `infrastructure_availability.rs`, `infrastructure_capacity.rs`, `infrastructure_reference.rs`, `infrastructure_restriction.rs`, `infrastructure_usage.rs`, `toll_charge_reference.rs`, `toll_location_reference.rs`, `toll_receipt_reference.rs`, `toll_reconciliation.rs`, `toll_usage_observation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `exemption_reference.rs`, `facility_binding.rs`, `infrastructure_assignment.rs`, `infrastructure_availability.rs`, `infrastructure_capacity.rs`, `infrastructure_reference.rs`, `infrastructure_restriction.rs`, `infrastructure_usage.rs`, `toll_charge_reference.rs`, `toll_location_reference.rs`, `toll_receipt_reference.rs`, `toll_reconciliation.rs`, `toll_usage_observation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified civil infrastructure and approved authority records
   ↓
Src Infrastructure interface composition
   ↓
allocation and toll-evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by facility, timestamp and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for facility ID, effective restriction, capacity, exact amount/unit and proof kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Toll reconciliation. Given proved passage, a USD 2 toll and no qualified settlement receipt, report observed usage and charged amount only. A waived charge needs issued exemption for the same occurrence; payment and posting remain separate. For this module, compare closure over `exemption_reference.rs`, `facility_binding.rs`, `infrastructure_assignment.rs`, `infrastructure_availability.rs`, `infrastructure_capacity.rs`, `infrastructure_reference.rs`, `infrastructure_restriction.rs`, `infrastructure_usage.rs`, `toll_charge_reference.rs`, `toll_location_reference.rs`, `toll_receipt_reference.rs`, `toll_reconciliation.rs`, `toll_usage_observation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
