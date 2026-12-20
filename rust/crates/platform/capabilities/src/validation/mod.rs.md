<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `activation_plan.rs`, `compatibility.rs`, `configuration.rs`, `context.rs`, `dependency_graph.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle_transition.rs`, `manifest.rs`, `profile.rs`, `provider.rs`, `registry_integrity.rs`. The pinned owner design declares `src/validation/mod.rs` at line 2180.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. Expose the mapped local interfaces: `activation_plan.rs`, `compatibility.rs`, `configuration.rs`, `context.rs`, `dependency_graph.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle_transition.rs`, `manifest.rs`, `profile.rs`, `provider.rs`, `registry_integrity.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `activation_plan.rs`, `compatibility.rs`, `configuration.rs`, `context.rs`, `dependency_graph.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle_transition.rs`, `manifest.rs`, `profile.rs`, `provider.rs`, `registry_integrity.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved provider inventory and available version evidence
   ↓
Src Validation module boundary
   ↓
admission and deployment review
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A depends on B and B on A; activation stops without executing either or altering current catalogue. An unavailable optional dependency yields explicit degraded mode only if documented. In a synthetic composition fixture, import each previously qualified child (`activation_plan.rs`, `compatibility.rs`, `configuration.rs`, `context.rs`, `dependency_graph.rs`, `descriptor.rs`, `evidence.rs`, `lifecycle_transition.rs`, `manifest.rs`, `profile.rs`, `provider.rs`, `registry_integrity.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
