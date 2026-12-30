## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Resource damaged scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource damaged contract in Economic Events `events/losses`. The pinned owner design declares `src/events/losses/resource_damaged.rs` at line 791.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Record authorized status and documentation only, no physical procedure. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified external loss records
   ↓
Resource damaged scoped evidence
   ↓
Loss fact descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/losses records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `resource_ref`, `quantity`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Observation records damage to 3 of 10 units while no disposal is evidenced. Preserve damaged quantity and available evidence separately rather than infer ownership loss or a write-off.
