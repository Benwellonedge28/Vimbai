<!-- Src Capabilities Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `capability_classification.rs`, `experimental_capability.rs`, `mandatory_capability.rs`, `optional_capability.rs`. The pinned owner design declares `src/capabilities/classification/mod.rs` at line 925.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep base, tenant, Book and user settings distinct; overrides affect only explicit fields and cannot grant security rights. Resolve provider readiness separately and stage dependency conflicts. Expose only the mapped local interfaces: `capability_classification.rs`, `experimental_capability.rs`, `external_capability.rs`, `mandatory_capability.rs`, `optional_capability.rs`. Importing creates no permission, network action or configuration mutation. Expose each previously verified child interface only in its declared role: `capability_classification.rs`, `experimental_capability.rs`, `mandatory_capability.rs`, `optional_capability.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed catalogue and effective scoped settings
   ↓
Src Capabilities Classification module boundary
   ↓
admin configuration publication
~~~

# Scalability

No semantic limit is imposed on eligible capabilities / classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnresolved`, `OverrideOutOfScope`, `ConflictRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `feature_id`, `configuration_revision`, `precedence_ref`, `dependency_refs`, `requested_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A user-only flag change does not alter organisation settings. A beta dependency cannot silently enable a capability that needs an approved ready provider. In a synthetic composition fixture, import each previously qualified child (`capability_classification.rs`, `experimental_capability.rs`, `mandatory_capability.rs`, `optional_capability.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
