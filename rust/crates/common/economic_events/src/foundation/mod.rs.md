## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An economic event.

<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `economic_event.rs`, `event_capabilities.rs`, `event_constraints.rs`, `event_context.rs`, `event_definition.rs`, `event_descriptor.rs`, `event_envelope.rs`, `event_payload.rs`, `event_schema.rs`, `event_status.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 405.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `economic_event`, `event_capabilities`, `event_constraints`, `event_context`, `event_definition`, `event_descriptor`, `event_envelope`, `event_payload`, `event_schema`, `event_status`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Keep the previously verified interfaces `economic_event.rs`, `event_capabilities.rs`, `event_constraints.rs`, `event_context.rs`, `event_definition.rs`, `event_descriptor.rs`, `event_envelope.rs`, `event_payload.rs`, `event_schema.rs`, `event_status.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Domain evidence and registered definitions
   ↓
Src Foundation composition boundary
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

**Proposed; NotRun.** Scope, stable identity and exact temporal facts (NotRun). Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. Exercise the composition with the verified neighboring interfaces `economic_event.rs`, `event_capabilities.rs`, `event_constraints.rs`, `event_context.rs`, `event_definition.rs`, `event_descriptor.rs`, `event_envelope.rs`, `event_payload.rs`, `event_schema.rs`, `event_status.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
