## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Economic_Events external event mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the external event mapping contract in Economic Events `interoperability`. Planned Rust target: `src/interoperability/external_event_mapping.rs`. See pinned Economic Events design at source line 974. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require explicit source type, scope, semantics and unmapped handling. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Approved schema and external mappings
   ↓
Economic_Events external event mapping contract
   ↓
Typed economic event import/export
~~~

# Scalability

No semantic limit is imposed on valid interoperability records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by pinned source schema, scope and registered definition edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage inputs apart from live registry, use bounded streaming and only activate a fully verified approved snapshot.

# Errors

Use typed UnsupportedSchema / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `profile_ref`, `external_ref`, `version`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Schema update and legacy interop (NotRun).** Stage new registry edition with same number of definitions but one missing required source mapping; reject without mutating active pointer. Existing compatible records are decoded under original semantics; unknown mandatory meanings are not promoted into confirmed facts. Simulate loss after durable accepted snapshot activation and resolve original ID without double applying. Verify the external event mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
