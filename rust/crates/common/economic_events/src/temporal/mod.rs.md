## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

When it happened and when it became known.

<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `effective_time.rs`, `event_interval.rs`, `knowledge_time.rs`, `measurement_time.rs`, `observation_time.rs`, `occurrence_time.rs`, `recording_time.rs`, `temporal_validation.rs`, `uncertain_time.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 807.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `effective_time`, `event_interval`, `knowledge_time`, `measurement_time`, `observation_time`, `occurrence_time`, `recording_time`, `settlement_time`, `temporal_validation`, `uncertain_time`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Keep the previously verified interfaces `effective_time.rs`, `event_interval.rs`, `knowledge_time.rs`, `measurement_time.rs`, `observation_time.rs`, `occurrence_time.rs`, `recording_time.rs`, `temporal_validation.rs`, `uncertain_time.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Temporal evidence and Calendar definitions
   ↓
Src Temporal composition boundary
   ↓
Bitemporal event queries
~~~

# Scalability

No semantic limit is imposed on valid temporal records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `effective_at`, `observed_at`, `recorded_at`, `precision`, `calendar_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Scope, stable identity and exact temporal facts (NotRun). Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. Exercise the composition with the verified neighboring interfaces `effective_time.rs`, `event_interval.rs`, `knowledge_time.rs`, `measurement_time.rs`, `observation_time.rs`, `occurrence_time.rs`, `recording_time.rs`, `temporal_validation.rs`, `uncertain_time.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
