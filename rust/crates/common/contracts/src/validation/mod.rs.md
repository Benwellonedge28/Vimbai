## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `amendment_validation.rs`, `clause_validation.rs`, `conflict_detection.rs`, `consideration_validation.rs`, `obligation_validation.rs`, `party_validation.rs`, `relationship_validation.rs`, `resource_budget_validation.rs`, `schema_validation.rs`, `semantic_validation.rs`, `structural_validation.rs`, `temporal_validation.rs`, `validation_context.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 1253.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `amendment_validation`, `clause_validation`, `conflict_detection`, `consideration_validation`, `obligation_validation`, `party_validation`, `relationship_validation`, `resource_budget_validation`, `schema_validation`, `semantic_validation`, `structural_validation`, `temporal_validation`, `validation_context`, `validation_report`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal. Expose each previously verified child interface only in its declared role: `amendment_validation.rs`, `clause_validation.rs`, `conflict_detection.rs`, `consideration_validation.rs`, `obligation_validation.rs`, `party_validation.rs`, `relationship_validation.rs`, `resource_budget_validation.rs`, `schema_validation.rs`, `semantic_validation.rs`, `structural_validation.rs`, `temporal_validation.rs`, `validation_context.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
Approved scoped fixtures and owner evidence
   ↓
Src Validation module boundary
   ↓
Contract readiness checks
~~~

# Scalability

No semantic limit is imposed on valid validation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned fixture/contract edition and stable diagnostic identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated expected results and bounded synthetic workloads; no live owner actions.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CutoffUnknown / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `check_ref`, `scope`, `expected`, `observed`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Validation and workload comparisons (NotRun). For seeded synthetics, compare serial and parallel native validation and whole/streamed sets against reference result with identical authoritative scopes. Track no-coverage, rejected, indeterminate and qualified states separately before measuring responsiveness. Baseline existing tests and runtime proposed cases use distinct evidence categories. In a synthetic composition fixture, import each previously qualified child (`amendment_validation.rs`, `clause_validation.rs`, `conflict_detection.rs`, `consideration_validation.rs`, `obligation_validation.rs`, `party_validation.rs`, `relationship_validation.rs`, `resource_budget_validation.rs`, `schema_validation.rs`, `semantic_validation.rs`, `structural_validation.rs`, `temporal_validation.rs`, `validation_context.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
