## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Resource acquisition scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource acquisition contract in Economic Events `events/acquisition`. The pinned owner design declares `src/events/acquisition/resource_acquisition.rs` at line 522.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Associate independently accepted quantity and eligible resource scope. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified source transactions
   ↓
Resource acquisition scoped evidence
   ↓
Acquisition fact descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/acquisition records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `object_ref`, `quantity`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Observation reports three durable units received by one Book with an unqualified value. Keep receipt quantity and missing measurement separate; no posting inferred.
