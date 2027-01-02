## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Economic_Events classification validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification validation contract in Economic Events `classification`. Planned Rust target: `src/classification/classification_validation.rs`. See pinned Economic Events design at source line 431. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Refuse unsupported categories or classification of missing evidence as confirmed. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Approved taxonomy and qualified fact
   ↓
Economic_Events classification validation contract
   ↓
Economic Event classification
~~~

# Scalability

No semantic limit is imposed on valid classification records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `scheme_ref`, `edition`, `event_ref`, `classification`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Scope, stable identity and exact temporal facts (NotRun).** Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. Verify the classification validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
