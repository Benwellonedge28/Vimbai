## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: the checks are in `EditionBuilder::build` and the constructors of each type.

<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `assignment.rs`, `code.rs`, `completeness.rs`, `concept.rs`, `crosswalk.rs`, `hierarchy.rs`, `mapping.rs`, `namespace.rs`, `registry.rs`, `relationships.rs`, `scheme.rs`, `temporal.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 799.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Schema validity and genuine owner evidence are distinct; retain unresolved inputs and refuse false zero or pass. Expose only the applicable mapped interfaces: `assignment.rs`, `code.rs`, `completeness.rs`, `concept.rs`, `crosswalk.rs`, `hierarchy.rs`, `mapping.rs`, `namespace.rs`, `registry.rs`, `relationships.rs`, `scheme.rs`, `temporal.rs`, `validation_report.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `assignment.rs`, `code.rs`, `completeness.rs`, `concept.rs`, `crosswalk.rs`, `hierarchy.rs`, `mapping.rs`, `namespace.rs`, `registry.rs`, `relationships.rs`, `scheme.rs`, `temporal.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed code source evidence and isolated fixtures
   ↓
Src Validation module boundary
   ↓
verification and authorized diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnverified`, `NotRun`, `InputMalformed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `scope_ref`, `input_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid formatted code belongs to an unverified source edition. Preserve evidence reference but refuse classification qualification. In a synthetic composition fixture, import each previously qualified child (`assignment.rs`, `code.rs`, `completeness.rs`, `concept.rs`, `crosswalk.rs`, `hierarchy.rs`, `mapping.rs`, `namespace.rs`, `registry.rs`, `relationships.rs`, `scheme.rs`, `temporal.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
