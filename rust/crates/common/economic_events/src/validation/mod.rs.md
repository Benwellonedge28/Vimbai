## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `evidence_validation.rs`, `identity_validation.rs`, `measurement_validation.rs`, `participant_validation.rs`, `relationship_validation.rs`, `resource_budget_validation.rs`, `resource_validation.rs`, `schema_validation.rs`, `structural_validation.rs`, `temporal_validation.rs`, `validation_context.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 953.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `evidence_validation`, `identity_validation`, `measurement_validation`, `participant_validation`, `relationship_validation`, `resource_budget_validation`, `resource_validation`, `schema_validation`, `structural_validation`, `temporal_validation`, `validation_context`, `validation_report`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `evidence_validation.rs`, `identity_validation.rs`, `measurement_validation.rs`, `participant_validation.rs`, `relationship_validation.rs`, `resource_budget_validation.rs`, `resource_validation.rs`, `schema_validation.rs`, `structural_validation.rs`, `temporal_validation.rs`, `validation_context.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
Versioned declarations and qualified facts
   ↓
Src Validation module boundary
   ↓
Independent readiness gate
~~~

# Scalability

No semantic limit is imposed on valid validation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by fixture seed, recorded source edition and stable diagnostic identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated deterministic fixtures and independently compare reference output before timing.

# Errors

Use typed FixtureInvalid / ValidationFailed / CoverageMissing / NotRun outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `rule_ref`, `fact_ref`, `edition`, `expected`, `observed`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Validation and scale (NotRun). Compare seeded canonical encoding and semantic outcomes between serial and concurrent validation; reordered evidence with same qualified canonical semantics yields same values, while mismatched authority fails deterministically. Page or stream under explicit execution budgets, preserving all facts and blocked cause. Measure only after reference parity; report independent Passed, Failed, Blocked and NotRun. In a synthetic composition fixture, import each previously qualified child (`evidence_validation.rs`, `identity_validation.rs`, `measurement_validation.rs`, `participant_validation.rs`, `relationship_validation.rs`, `resource_budget_validation.rs`, `resource_validation.rs`, `schema_validation.rs`, `structural_validation.rs`, `temporal_validation.rs`, `validation_context.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
