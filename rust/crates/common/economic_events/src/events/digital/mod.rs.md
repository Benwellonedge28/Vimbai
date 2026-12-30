## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

# Ownership

This file owns the events / digital module surface contract in Economic Events `events/digital`. Planned Rust target: `src/events/digital/mod.rs`. See pinned [Economic Events design](../../../ECONOMIC-EVENTS-DESIGN.md) at source line 760. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `digital_resource_created`, `digital_resource_transferred`, `digital_right_expired`, `digital_service_consumed`, `token_destroyed`, `token_issued`, `token_redeemed`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

Compose only separately qualified child descriptors: creation, transfer, rights expiry, service consumption, and observed token issue, redemption and destruction must retain distinct kinds even for the same resource.

# Integration

```text
Authorized administrative digital asset records
   ↓
events / digital module surface
   ↓
Digital event descriptors
```

Use explicit approved inputs and preserve qualification and source identity separately. A message acknowledgement proves neither occurrence nor applied domain outcome.

# Scalability

No semantic limit is imposed on valid events/digital records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `resource_ref`, `unit`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Synthetic records confirm creation of ten units and redemption of three units; a separate service consumption notice lacks owner evidence. The facade returns qualified creation and redemption plus unqualified consumption, never a settlement or durable posting.

See [D141-D](../../../ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-d) (NotRun). Vary qualification by independently supported quantities and owner receipt; notice or proposal cannot become completed or posted. Include one explicit violation of the file-level invariant and compare scoped outcomes.
