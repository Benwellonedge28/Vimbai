## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`EventFamily`: commitment, exchange, transfer, acceptance and settlement.

<!-- Event family scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the event family contract in Economic Events `events`. The pinned owner design declares `src/events/event_family.rs` at line 514.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Version reusable family classification, not producing domain. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Authorized domain records
   ↓
Event family scoped evidence
   ↓
Economic event family registry
~~~

# Scalability

No semantic limit is imposed on valid events records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `family`, `type`, `edition`, `scope`, `source_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Two leaf event types share a family label but differ declared owner effect. Preserve type identity so observed receipt and proposed commitment stay independently qualified.
