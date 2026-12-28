# validation/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Each thing is checked where it is made, and all of them together in `registry/builder.rs`. Nothing can be looked up before that.

<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `code.rs`, `completeness.rs`, `definition.rs`, `denomination.rs`, `effective_period.rs`, `identity.rs`, `jurisdiction.rs`, `lifecycle.rs`, `precision.rs`, `relationships.rs`, `uniqueness.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 513.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Verify semantic identity and numeric kind as well as syntax. Treat missing quote, explicitly zero input and unsupported code separately without claiming a new result. Expose only the applicable mapped interfaces: `code.rs`, `completeness.rs`, `definition.rs`, `denomination.rs`, `effective_period.rs`, `identity.rs`, `jurisdiction.rs`, `lifecycle.rs`, `precision.rs`, `relationships.rs`, `uniqueness.rs`, `validation_report.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `code.rs`, `completeness.rs`, `definition.rs`, `denomination.rs`, `effective_period.rs`, `identity.rs`, `jurisdiction.rs`, `lifecycle.rs`, `precision.rs`, `relationships.rs`, `uniqueness.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
direct source observations and isolated fixtures
   ↓
Src Validation module boundary
   ↓
scoped verification and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCurrency`, `EvidenceIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_code`, `canonical_id`, `evidence_ref`, `verification_kind`, `source_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Verify that unknown code cannot be posted with the compatibility display scale and a known zero amount stays exact without inventing an FX rate. In a synthetic composition fixture, import each previously qualified child (`code.rs`, `completeness.rs`, `definition.rs`, `denomination.rs`, `effective_period.rs`, `identity.rs`, `jurisdiction.rs`, `lifecycle.rs`, `precision.rs`, `relationships.rs`, `uniqueness.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
