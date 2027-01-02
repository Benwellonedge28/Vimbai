## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Revaluation determined scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the revaluation determined contract in Economic Events `events/measurement_changes`. The pinned owner design declares `src/events/measurement_changes/revaluation_determined.rs` at line 669.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Use accepted approved measurement and exact effective scope. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified Calculation and Accounting evidence
   ↓
Revaluation determined scoped evidence
   ↓
Measurement observation descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/measurement changes records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `measure_ref`, `basis`, `cutoff`, `source_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** An owner estimate 100 at date D and distinct estimate 110 at D plus one can coexist with source revision references. Display equality of scope does not prove final confirmation of either.
