<!-- Src Datasets module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named datasets module interfaces, including `classification.rs`, `compatibility.rs`, `completeness.rs`, `contents.rs`, `coverage.rs`, `dataset.rs`, `dependencies.rs`, `descriptor.rs`, `lifecycle.rs`, `manifest.rs`, `ownership.rs`, `provenance.rs`. The pinned owner design declares `src/datasets/mod.rs` at line 520.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. Expose the mapped local interfaces: `classification.rs`, `compatibility.rs`, `completeness.rs`, `contents.rs`, `coverage.rs`, `dataset.rs`, `dependencies.rs`, `descriptor.rs`, `kinds/`, `lifecycle.rs`, `manifest.rs`, `ownership.rs`, `provenance.rs`, `requirements.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `classification.rs`, `compatibility.rs`, `completeness.rs`, `contents.rs`, `coverage.rs`, `dataset.rs`, `dependencies.rs`, `descriptor.rs`, `lifecycle.rs`, `manifest.rs`, `ownership.rs`, `provenance.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Src Datasets module boundary
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible datasets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new unsupported currency string is not assumed to be a known two-decimal currency in a qualified operation. In a synthetic composition fixture, import each previously qualified child (`classification.rs`, `compatibility.rs`, `completeness.rs`, `contents.rs`, `coverage.rs`, `dataset.rs`, `dependencies.rs`, `descriptor.rs`, `lifecycle.rs`, `manifest.rs`, `ownership.rs`, `provenance.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
