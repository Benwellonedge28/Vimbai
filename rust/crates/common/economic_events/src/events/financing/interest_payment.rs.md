## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Interest payment scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the interest payment contract in Economic Events `events/financing`. The pinned owner design declares `src/events/financing/interest_payment.rs` at line 638.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Match original debt interest component and applied funds evidence. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Treasury, contract and payment evidence
   ↓
Interest payment scoped evidence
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

**Proposed; NotRun.** An event record claims USD3 interest, independently qualified provider receipt only USD2 and no allocation. Retain distinct claimed and observed quantities rather than certify complete settlement.
