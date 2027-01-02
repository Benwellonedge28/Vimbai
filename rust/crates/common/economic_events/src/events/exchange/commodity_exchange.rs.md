## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Commodity exchange scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the commodity exchange contract in Economic Events `events/exchange`. The pinned owner design declares `src/events/exchange/commodity_exchange.rs` at line 541.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Use eligible identified units and delivery scope, never execute exchange. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified exchange counterpart facts
   ↓
Commodity exchange scoped evidence
   ↓
Exchange descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/exchange records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `party_refs`, `leg_refs`, `units`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Two exchanged inventory lots have the same quantity but different grade and owner. Preserve exact distinct grade/quantity legs; absent qualified custody acknowledgement leaves affected leg unaccepted.
