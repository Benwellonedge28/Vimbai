<!-- Src Allocation Drivers module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation drivers module interfaces, including `driver_applicability.rs`, `driver_definition.rs`, `driver_identity.rs`, `driver_measurement_period.rs`, `driver_observation.rs`, `driver_quality.rs`, `driver_registry.rs`, `driver_revision.rs`, `driver_source.rs`, `missing_driver_evidence.rs`, `verification.rs`. The pinned owner design declares `src/allocation_drivers/mod.rs` at line 1656.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `consumption`, `custom`, `driver_applicability.rs`, `driver_definition.rs`, `driver_identity.rs`, `driver_measurement_period.rs`, `driver_observation.rs`, `driver_quality.rs`, `driver_registry.rs`, `driver_revision.rs`, `driver_source.rs`, `equipment`, `facilities`, `financial`, `headcount`, `labour`, `missing_driver_evidence.rs`, `transactions`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Expose each previously verified child interface only in its declared role: `driver_applicability.rs`, `driver_definition.rs`, `driver_identity.rs`, `driver_measurement_period.rs`, `driver_observation.rs`, `driver_quality.rs`, `driver_registry.rs`, `driver_revision.rs`, `driver_source.rs`, `missing_driver_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified measurement authorities and Costing rules
   ↓
Src Allocation Drivers module boundary
   ↓
authorized Costing inputs and accountability review
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by driver scope and evidence version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for driver kind/version, compatible exact measure and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Cost-pool basis and allocation. A qualified USD 90 input uses verified headcount 2 and 1 as a driver. Only accept an independent Costing output matching approved USD 60 and USD 30 basis; legacy equal shares or exclusion/omission cannot qualify solely because total is USD 90. No new journal from an allocation view. In a synthetic composition fixture, import each previously qualified child (`driver_applicability.rs`, `driver_definition.rs`, `driver_identity.rs`, `driver_measurement_period.rs`, `driver_observation.rs`, `driver_quality.rs`, `driver_registry.rs`, `driver_revision.rs`, `driver_source.rs`, `missing_driver_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
