## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Resource utilisation scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource utilisation contract in Economic Events `events/consumption`. The pinned owner design declares `src/events/consumption/resource_utilisation.rs` at line 570.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Keep measured use apart from available capacity and ownership. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Owners of qualified use records
   ↓
Resource utilisation scoped evidence
   ↓
Consumption descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/consumption records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `resource_ref`, `quantity_unit`, `period`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Record 3 observed service hours from a planned 5 at cut C. Distinguish two unobserved hours from zero use and do not mark the plan executed.
