## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `registry/event_type_registry.rs`; the rest waits for a user that needs it.

# Ownership

This file owns the organisation contract in Economic Events `registry/overlays`. Planned Rust target: `src/registry/overlays/organisation.rs`. See pinned [Economic Events design](../../../ECONOMIC-EVENTS-DESIGN.md) at pinned source line 938. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners.

# Invariants

Permit organization-scoped fields without bypassing source/owner verification. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

A staged organisation overlay cannot replace mandatory source evidence or change active state if rejected; it preserves historical readers' original edition.

# Integration

```text
Qualified overlay publishers
   ↓
organisation
   ↓
Scope-aware economic definitions
```

Use explicit approved inputs and preserve qualification and source identity separately. A message acknowledgement proves neither occurrence nor applied domain outcome.

# Scalability

No semantic limit is imposed on valid registry/overlays records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by pinned source schema, scope and registered definition edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage inputs apart from live registry, use bounded streaming and only activate a fully verified approved snapshot.

# Errors

Use typed UnsupportedSchema / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `base_ref`, `overlay_ref`, `scope`, `edition`, `precedence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Stage a candidate adding an organisation label but removing mandatory source mapping. Reject admission, retain the active edition, and show that prior records still decode under their original registry.

Shared acceptance context: See [D141-F](../../../ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-f) (NotRun). Keep row counts and schema shape constant while changing one qualified reference; refuse activation. Include one explicit violation of the file-level invariant and compare scoped outcomes.
