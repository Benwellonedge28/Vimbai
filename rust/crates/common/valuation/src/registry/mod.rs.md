<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `basis_index.rs`, `capability_index.rs`, `model_discovery.rs`, `model_lookup.rs`, `model_registration.rs`, `registry.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `version_index.rs`. The pinned owner design declares `src/registry/mod.rs` at line 1099.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. Expose only the mapped local interfaces: `basis_index.rs`, `capability_index.rs`, `model_discovery.rs`, `model_lookup.rs`, `model_registration.rs`, `registry.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `version_index.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `basis_index.rs`, `capability_index.rs`, `model_discovery.rs`, `model_lookup.rs`, `model_registration.rs`, `registry.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `version_index.rs`. Importing the group dispatches no work.

# Integration

~~~text
explicit asset identifier and authorized input set
   ↓
Src Registry module boundary
   ↓
valuation request qualification
~~~

# Scalability

No semantic limit is imposed on eligible registry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two assets have the same assessed amount but different custodians and evidence; substitution is rejected. In a synthetic composition fixture, import each previously qualified child (`basis_index.rs`, `capability_index.rs`, `model_discovery.rs`, `model_lookup.rs`, `model_registration.rs`, `registry.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `version_index.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
