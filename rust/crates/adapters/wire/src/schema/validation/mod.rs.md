<!-- Src Schema Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `constraint_validation.rs`, `field_validation.rs`, `reference_validation.rs`, `schema_integrity.rs`, `schema_validation.rs`. The pinned owner design declares `src/schema/validation/mod.rs` at line 960.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. Expose only the mapped local interfaces: `constraint_validation.rs`, `field_validation.rs`, `reference_validation.rs`, `schema_integrity.rs`, `schema_validation.rs`. Importing starts neither processing nor financial effects. Expose each previously verified child interface only in its declared role: `constraint_validation.rs`, `field_validation.rs`, `reference_validation.rs`, `schema_integrity.rs`, `schema_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved contract and immutable source data
   ↓
Src Schema Validation module boundary
   ↓
Wire envelope and owning API adapter
~~~

# Scalability

No semantic limit is imposed on eligible schema / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unsupported required schema returns its typed incompatibility without a side effect or a misleading successful response. In a synthetic composition fixture, import each previously qualified child (`constraint_validation.rs`, `field_validation.rs`, `reference_validation.rs`, `schema_integrity.rs`, `schema_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
