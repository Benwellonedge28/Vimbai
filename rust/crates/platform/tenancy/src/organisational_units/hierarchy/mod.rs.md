<!-- Src Organisational Units Hierarchy module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named hierarchy module interfaces, including `child_unit.rs`, `cycle_detection.rs`, `hierarchy_resolution.rs`, `hierarchy_traversal.rs`, `hierarchy_validation.rs`, `parent_unit.rs`. The pinned owner design declares `src/organisational_units/hierarchy/mod.rs` at line 496.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. Expose only these mapped local interfaces: `child_unit.rs`, `cycle_detection.rs`, `hierarchy_resolution.rs`, `hierarchy_traversal.rs`, `hierarchy_validation.rs`, `parent_unit.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `child_unit.rs`, `cycle_detection.rs`, `hierarchy_resolution.rs`, `hierarchy_traversal.rs`, `hierarchy_validation.rs`, `parent_unit.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Src Organisational Units Hierarchy module boundary
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible organisational units / hierarchy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Move a unit after close of reporting period. Historical reports retain the old parent; fresh membership is checked before new access. In a synthetic composition fixture, import each previously qualified child (`child_unit.rs`, `cycle_detection.rs`, `hierarchy_resolution.rs`, `hierarchy_traversal.rs`, `hierarchy_validation.rs`, `parent_unit.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
