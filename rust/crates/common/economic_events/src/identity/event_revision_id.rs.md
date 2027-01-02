## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `identity/event_id.rs`, `identity/event_namespace.rs`; the rest waits for a user that needs it.

<!-- Economic_Events event revision id contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the event revision id contract in Economic Events `identity`. Planned Rust target: `src/identity/event_revision_id.rs`. See pinned Economic Events design at source line 413. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Uniquely identify successor version while preserving original stable ID. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Authorized source identifiers
   ↓
Economic_Events event revision id contract
   ↓
Scoped canonical event identity
~~~

# Scalability

No semantic limit is imposed on valid identity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `namespace`, `event_id`, `source_id`, `revision_id`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Scope, stable identity and exact temporal facts (NotRun).** Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. Verify the event revision id result tracks its own scoped evidence; an unavailable owner result stays unresolved.
