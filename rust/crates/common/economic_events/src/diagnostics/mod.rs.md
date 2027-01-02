## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Diagnostics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ambiguous_classification.rs`, `conflicting_evidence.rs`, `diagnostic.rs`, `duplicate_candidate.rs`, `inconsistent_effect.rs`, `invalid_relationship.rs`, `missing_measurement.rs`, `missing_participant.rs`, `missing_resource.rs`, `unknown_event_type.rs`, `unsupported_schema.rs`. The pinned owner design declares `src/diagnostics/mod.rs` at line 1053.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `ambiguous_classification`, `conflicting_evidence`, `diagnostic`, `duplicate_candidate`, `inconsistent_effect`, `invalid_relationship`, `missing_measurement`, `missing_participant`, `missing_resource`, `unknown_event_type`, `unsupported_schema`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `ambiguous_classification.rs`, `conflicting_evidence.rs`, `diagnostic.rs`, `duplicate_candidate.rs`, `inconsistent_effect.rs`, `invalid_relationship.rs`, `missing_measurement.rs`, `missing_participant.rs`, `missing_resource.rs`, `unknown_event_type.rs`, `unsupported_schema.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified validation output
   ↓
Src Diagnostics interface composition
   ↓
Economic Events issue review
~~~

# Scalability

No semantic limit is imposed on valid diagnostics records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by fixture seed, recorded source edition and stable diagnostic identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated deterministic fixtures and independently compare reference output before timing.

# Errors

Use typed FixtureInvalid / ValidationFailed / CoverageMissing / NotRun outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `diagnostic_ref`, `scope`, `event_ref`, `category`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Validation and scale (NotRun). Compare seeded canonical encoding and semantic outcomes between serial and concurrent validation; reordered evidence with same qualified canonical semantics yields same values, while mismatched authority fails deterministically. Page or stream under explicit execution budgets, preserving all facts and blocked cause. Measure only after reference parity; report independent Passed, Failed, Blocked and NotRun. For this module, compare closure over `ambiguous_classification.rs`, `conflicting_evidence.rs`, `diagnostic.rs`, `duplicate_candidate.rs`, `inconsistent_effect.rs`, `invalid_relationship.rs`, `missing_measurement.rs`, `missing_participant.rs`, `missing_resource.rs`, `unknown_event_type.rs`, `unsupported_schema.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
