<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `compatibility.rs`, `cost_centre_mapping.rs`, `department_mapping.rs`, `financial_dimension_mapping.rs`, `hierarchy_mapping.rs`, `management_mapping.rs`, `membership_mapping.rs`, `organisation_unit_mapping.rs`, `resource_assignment_mapping.rs`, `responsibility_centre_mapping.rs`, `service_mapping.rs`, `validation.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 3296.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`compatibility`, `cost_centre_mapping`, `department_mapping`, `financial_dimension_mapping`, `hierarchy_mapping`, `management_mapping`, `membership_mapping`, `organisation_unit_mapping`, `resource_assignment_mapping`, `responsibility_centre_mapping`, `service_mapping`, `validation`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `cost_centre_mapping.rs`, `department_mapping.rs`, `financial_dimension_mapping.rs`, `hierarchy_mapping.rs`, `management_mapping.rs`, `membership_mapping.rs`, `organisation_unit_mapping.rs`, `resource_assignment_mapping.rs`, `responsibility_centre_mapping.rs`, `service_mapping.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized imports and exports
   ↓
Src Interoperability module boundary
   ↓
Versioned scope mappings
~~~

# Scalability

No semantic limit is imposed on valid interoperability records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by source namespace, scoped stable key and effective interval. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage separate output and never delete the old edition during comparison. Keep manifest and durable checkpoints for rollback.

# Errors

Use typed outcomes for AmbiguousMapping / MissingReference / SemanticMismatch / ActivationBlocked. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `source_namespace`, `external_id`, `local_ref`, `valid_interval`, `qualification`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Compatibility and cutover (NotRun). Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `cost_centre_mapping.rs`, `department_mapping.rs`, `financial_dimension_mapping.rs`, `hierarchy_mapping.rs`, `management_mapping.rs`, `membership_mapping.rs`, `organisation_unit_mapping.rs`, `resource_assignment_mapping.rs`, `responsibility_centre_mapping.rs`, `service_mapping.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
