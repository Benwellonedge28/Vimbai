<!-- Src Service Quality module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named service quality module interfaces, including `accessibility_requirement.rs`, `accessibility_validation.rs`, `assistance_binding.rs`, `complaint_evidence.rs`, `complaint_reference.rs`, `corrective_action_binding.rs`, `facility_accessibility.rs`, `journey_accessibility.rs`, `resource_accessibility.rs`, `service_failure.rs`, `service_level_reference.rs`, `service_observation.rs`, `service_quality_definition.rs`, `service_quality_snapshot.rs`. The pinned owner design declares `src/service_quality/mod.rs` at line 2027.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `accessibility_requirement.rs`, `accessibility_validation.rs`, `assistance_binding.rs`, `complaint_evidence.rs`, `complaint_reference.rs`, `corrective_action_binding.rs`, `facility_accessibility.rs`, `journey_accessibility.rs`, `resource_accessibility.rs`, `service_failure.rs`, `service_level_reference.rs`, `service_observation.rs`, `service_quality_definition.rs`, `service_quality_snapshot.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `accessibility_requirement.rs`, `accessibility_validation.rs`, `assistance_binding.rs`, `complaint_evidence.rs`, `complaint_reference.rs`, `corrective_action_binding.rs`, `facility_accessibility.rs`, `journey_accessibility.rs`, `resource_accessibility.rs`, `service_failure.rs`, `service_level_reference.rs`, `service_observation.rs`, `service_quality_definition.rs`, `service_quality_snapshot.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized service evidence and governed targets
   ↓
Src Service Quality module boundary
   ↓
restricted quality reviews
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by service occurrence and accepted evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for service/leg ID, requirement and decision edition, status and evidence coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Accessibility across legs. Leg A has current accessible vehicle and station evidence; leg B has the vehicle evidence but no qualified destination evidence. Whole journey status is unknown. Historical reassignment preserves older obligation evidence and does not expose assistance details to unrelated staff. In a synthetic composition fixture, import each previously qualified child (`accessibility_requirement.rs`, `accessibility_validation.rs`, `assistance_binding.rs`, `complaint_evidence.rs`, `complaint_reference.rs`, `corrective_action_binding.rs`, `facility_accessibility.rs`, `journey_accessibility.rs`, `resource_accessibility.rs`, `service_failure.rs`, `service_level_reference.rs`, `service_observation.rs`, `service_quality_definition.rs`, `service_quality_snapshot.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
