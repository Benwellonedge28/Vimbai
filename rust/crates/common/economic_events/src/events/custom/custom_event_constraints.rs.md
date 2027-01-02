## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Custom event constraints scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the custom event constraints contract in Economic Events `events/custom`. The pinned owner design declares `src/events/custom/custom_event_constraints.rs` at line 803.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Prevent extensions from claiming default effect authority. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Registered event schema owners
   ↓
Custom event constraints scoped evidence
   ↓
Custom semantic observations
~~~

# Scalability

No semantic limit is imposed on valid events/custom records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `definition_ref`, `fields`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** User-defined event schema requires typed quantity and reference edition. Preserve unknown optional fields, but a missing required quantity remains incomplete rather than zero.
