## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

# Ownership

This file owns the remittance contract in Economic Events `events/redistribution`. Planned Rust target: `src/events/redistribution/remittance.rs`. See pinned [Economic Events design](../../../ECONOMIC-EVENTS-DESIGN.md) at pinned source line 724. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Require independent actual transfer evidence, never move funds. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

Actual independent transfer evidence cannot be inferred from remittance dispatch or approval, and partial receipt leaves a residual.

# Integration

```text
Qualified contribution and transfer evidence
   ↓
remittance
   ↓
Redistribution event descriptors
```

Use explicit approved inputs and preserve qualification and source identity separately. A message acknowledgement proves neither occurrence nor applied domain outcome.

# Scalability

No semantic limit is imposed on valid events/redistribution records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `source_scope`, `recipient_ref`, `quantity`, `receipt`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Approve USD22.50 and acknowledge dispatch but keep remittance unconfirmed. An independent receipt for USD20 qualifies only that amount and USD2.50 remains unresolved.

Shared acceptance context: See [D141-D](../../../ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-d) (NotRun). Vary qualification by independently supported quantities and owner receipt; notice or proposal cannot become completed or posted. Include one explicit violation of the file-level invariant and compare scoped outcomes.
