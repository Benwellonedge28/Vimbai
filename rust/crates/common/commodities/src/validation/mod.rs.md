<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `certification.rs`, `characteristic.rs`, `classification.rs`, `composition.rs`, `definition.rs`, `grade.rs`, `identity.rs`, `measurement.rs`, `origin.rs`, `quality.rs`, `registry.rs`, `relationship.rs`, `specification.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 1020.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Edited local labels cannot change prior source definitions or imply availability. Expose only the applicable mapped interfaces: `certification.rs`, `characteristic.rs`, `classification.rs`, `composition.rs`, `definition.rs`, `grade.rs`, `identity.rs`, `measurement.rs`, `origin.rs`, `quality.rs`, `registry.rs`, `relationship.rs`, `specification.rs`, `validation_report.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `certification.rs`, `characteristic.rs`, `classification.rs`, `composition.rs`, `definition.rs`, `grade.rs`, `identity.rs`, `measurement.rs`, `origin.rs`, `quality.rs`, `registry.rs`, `relationship.rs`, `specification.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
frozen descriptor edition and scoped crosswalk
   ↓
Src Validation module boundary
   ↓
read-only compatibility and migration review
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `HistoricalEditionUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `target_revision`, `as_of`, `raw_code`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two imports have the same row counts but one commodity points to the wrong grade. Refuse qualified activation and preserve original metadata. In a synthetic composition fixture, import each previously qualified child (`certification.rs`, `characteristic.rs`, `classification.rs`, `composition.rs`, `definition.rs`, `grade.rs`, `identity.rs`, `measurement.rs`, `origin.rs`, `quality.rs`, `registry.rs`, `relationship.rs`, `specification.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
