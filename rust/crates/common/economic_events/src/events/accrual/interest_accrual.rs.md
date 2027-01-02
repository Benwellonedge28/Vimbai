## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Interest accrual in economic events; planned design only, no implementation claimed. -->

# Ownership

This file owns the interest accrual rule and qualification boundary within events. The pinned owner design declares `src/events/accrual/interest_accrual.rs` at line 626.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Use approved exact Calculation result and contractual basis, not rate guess. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. A synthetic event reports interest accrued for interval [1,2) with amount 10 and no cash payment. Accrued 10 cannot become paid or a durable posted result.

# Integration

~~~text
Accounting, HR and accepted service evidence
   ↓
Interest accrual in economic events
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

**Proposed; NotRun.** A synthetic event reports interest accrued for interval [1,2) with amount 10 and no cash payment. Accrued 10 cannot become paid or a durable posted result.
