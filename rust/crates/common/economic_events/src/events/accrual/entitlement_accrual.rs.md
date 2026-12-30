## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Entitlement accrual scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the entitlement accrual contract in Economic Events `events/accrual`. The pinned owner design declares `src/events/accrual/entitlement_accrual.rs` at line 629.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Bind original right and eligible accrual window. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Accounting, HR and accepted service evidence
   ↓
Entitlement accrual scoped evidence
   ↓
Accrual fact descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/accrual records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `period`, `qualified_units`, `source_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** A reference accrues 6 units at cut C1 and is revised to 5 at cut C2. Preserve both source versions; the second accrual is not a receipt for either amount.
