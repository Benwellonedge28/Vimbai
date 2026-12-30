## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The events as known on a day.

<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `effective_history.rs`, `event_revision.rs`, `historical_definition.rs`, `historical_event.rs`, `historical_reconstruction.rs`, `historical_schema.rs`, `knowledge_history.rs`. The pinned owner design declares `src/historical/mod.rs` at line 968.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `effective_history`, `event_revision`, `historical_definition`, `historical_event`, `historical_reconstruction`, `historical_schema`, `knowledge_history`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `effective_history.rs`, `event_revision.rs`, `historical_definition.rs`, `historical_event.rs`, `historical_reconstruction.rs`, `historical_schema.rs`, `knowledge_history.rs`. Importing the group dispatches no work.

# Integration

~~~text
Pinned definitions and recorded event history
   ↓
Src Historical module boundary
   ↓
As-of reconstruction
~~~

# Scalability

No semantic limit is imposed on valid historical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by causal edges, original scoped ID and effective/recorded cutoffs. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage local qualification without holding locks through external owner checks; use original operation identity after uncertainty.

# Errors

Use typed EpochConflict / DuplicateIntent / DependencyMissing / OutcomeUnknown outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_ref`, `effective_cutoff`, `recorded_cutoff`, `schema_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Partial fulfillment, concurrency and historical correction (NotRun). Version an original commitment of ten units, independently confirm six, then accept a correction to five under later recorded time. Old cutoff still reconstructs six versus four remaining; corrected cutoff five versus five. Replaying original operation does not double count. Incompatible cause or scope fails. Transport acknowledgements do not confer fulfillment or registry visibility. In a synthetic composition fixture, import each previously qualified child (`effective_history.rs`, `event_revision.rs`, `historical_definition.rs`, `historical_event.rs`, `historical_reconstruction.rs`, `historical_schema.rs`, `knowledge_history.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
