## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`EventError`, each with a fixed code: unreadable, definition, scope mismatch, conflict, and not determined.

# Ownership

This file owns the error contract in Economic Events `src`. Planned Rust target: `src/error.rs`. See pinned [Economic Events design](../ECONOMIC-EVENTS-DESIGN.md) at pinned source line 402. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Keep unknown classification, schema mismatch, evidence insufficiency and invalid scope distinct; no inferred acceptance. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

Unknown classification, unsupported schema, absent evidence and wrong scope must produce distinct typed outcomes; return no qualified event when scope is missing.

# Integration

```text
Scoped domain event producers
   ↓
error
   ↓
Economic Events public value interfaces
```

Use explicit approved inputs and preserve qualification and source identity separately. A message acknowledgement proves neither occurrence nor applied domain outcome.

# Scalability

No semantic limit is imposed on valid src records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `scope`, `contract_version`, `definition_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Use source ID 8 from separate Books and preserve distinct scoped IDs. Omit scope and expect an invalid-scope result without reusing either successful ID or converting date-only evidence to a fabricated time.

Shared acceptance context: See [D141-A](../ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-a) (NotRun). Hold labels or apparent amounts equal while changing authoritative identities; reject mismatched scope. Include one explicit violation of the file-level invariant and compare scoped outcomes.
