## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Updates interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `definition_update.rs`, `schema_update.rs`, `snapshot_activation.rs`, `update_compatibility.rs`, `update_manifest.rs`, `update_validation.rs`. The pinned owner design declares `src/updates/mod.rs` at line 1044.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `definition_update`, `schema_update`, `snapshot_activation`, `update_compatibility`, `update_manifest`, `update_validation`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `definition_update.rs`, `schema_update.rs`, `snapshot_activation.rs`, `update_compatibility.rs`, `update_manifest.rs`, `update_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved staged registry and schema revisions
   ↓
Src Updates interface composition
   ↓
Verified event registry activation
~~~

# Scalability

No semantic limit is imposed on valid updates records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by pinned source schema, scope and registered definition edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage inputs apart from live registry, use bounded streaming and only activate a fully verified approved snapshot.

# Errors

Use typed UnsupportedSchema / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `target_ref`, `base_ref`, `manifest_ref`, `edition`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Schema update and legacy interop (NotRun). Stage new registry edition with same number of definitions but one missing required source mapping; reject without mutating active pointer. Existing compatible records are decoded under original semantics; unknown mandatory meanings are not promoted into confirmed facts. Simulate loss after durable accepted snapshot activation and resolve original ID without double applying. For this module, compare closure over `definition_update.rs`, `schema_update.rs`, `snapshot_activation.rs`, `update_compatibility.rs`, `update_manifest.rs`, `update_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
