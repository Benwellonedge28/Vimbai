## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Drawdown scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the drawdown contract in Economic Events `events/financing`. The pinned owner design declares `src/events/financing/drawdown.rs` at line 636.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Record separately verified actual funded amount, not facility cap. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Treasury, contract and payment evidence
   ↓
Drawdown scoped evidence
   ↓
Financing descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/financing records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `facility_ref`, `amount_currency`, `component`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Fixture approved ceiling is USD30; two observed events qualify at 10 and 3. Exact observed drawdown is 13 in the shared scope, not 30; duplicate event preserves the original contribution once.
