## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Economic_Events resource budget validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource budget validation contract in Economic Events `validation`. Planned Rust target: `src/validation/resource_budget_validation.rs`. See pinned Economic Events design at source line 957. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply execution limits with resumable response; no business cardinality ceiling. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Versioned declarations and qualified facts
   ↓
Economic_Events resource budget validation contract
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

**Proposed; NotRun.** **Validation and scale (NotRun).** Compare seeded canonical encoding and semantic outcomes between serial and concurrent validation; reordered evidence with same qualified canonical semantics yields same values, while mismatched authority fails deterministically. Page or stream under explicit execution budgets, preserving all facts and blocked cause. Measure only after reference parity; report independent Passed, Failed, Blocked and NotRun. Verify the resource budget validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
