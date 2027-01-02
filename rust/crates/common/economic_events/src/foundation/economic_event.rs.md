## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`EconomicEvent` and `check`: the legs its kind needs are there and those it never carries are not, it is not written down before it happens, and a contract or event it points at is the same Book's (D141-E).

| Rule | Where it is tested |
| --- | --- |
| An event cannot correct another Book's or name its contract | `an_event_that_matches_another_books_byte_for_byte_cannot_correct_it_or_name_its_contract` in `tests.rs` |

<!-- Economic_Events economic event contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the economic event contract in Economic Events `foundation`. Planned Rust target: `src/foundation/economic_event.rs`. See pinned Economic Events design at source line 398. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Describe qualified economic fact without invoking business execution or journal posting. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Domain evidence and registered definitions
   ↓
Economic_Events economic event contract
   ↓
Economic Events facts
~~~

# Scalability

No semantic limit is imposed on valid foundation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `definition_ref`, `schema_rev`, `scope`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Scope, stable identity and exact temporal facts (NotRun).** Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. Verify the economic event result tracks its own scoped evidence; an unavailable owner result stays unresolved.
