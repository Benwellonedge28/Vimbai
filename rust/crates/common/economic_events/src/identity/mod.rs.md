## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The names an event is known by.

<!-- Src Identity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `causation_id.rs`, `correlation_id.rs`, `event_id.rs`, `event_namespace.rs`, `event_reference.rs`, `event_revision_id.rs`, `event_schema_id.rs`, `event_type_id.rs`, `external_event_id.rs`, `identity_validation.rs`, `source_event_id.rs`. The pinned owner design declares `src/identity/mod.rs` at line 418.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `causation_id`, `correlation_id`, `event_id`, `event_namespace`, `event_reference`, `event_revision_id`, `event_schema_id`, `event_type_id`, `external_event_id`, `identity_validation`, `source_event_id`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `causation_id.rs`, `correlation_id.rs`, `event_id.rs`, `event_namespace.rs`, `event_reference.rs`, `event_revision_id.rs`, `event_schema_id.rs`, `event_type_id.rs`, `external_event_id.rs`, `identity_validation.rs`, `source_event_id.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized source identifiers
   ↓
Src Identity interface composition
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

**Proposed; NotRun.** Scope, stable identity and exact temporal facts (NotRun). Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. For this module, compare closure over `causation_id.rs`, `correlation_id.rs`, `event_id.rs`, `event_namespace.rs`, `event_reference.rs`, `event_revision_id.rs`, `event_schema_id.rs`, `event_type_id.rs`, `external_event_id.rs`, `identity_validation.rs`, `source_event_id.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
