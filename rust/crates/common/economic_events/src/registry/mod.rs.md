## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The kinds of event held.

<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `event_definition_registry.rs`, `event_schema_registry.rs`, `event_type_registry.rs`, `registry_lookup.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `registry_validation.rs`, `registry_versioning.rs`. The pinned owner design declares `src/registry/mod.rs` at line 916.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `event_definition_registry`, `event_schema_registry`, `event_type_registry`, `registry_lookup`, `registry_overlay`, `registry_snapshot`, `registry_validation`, `registry_versioning`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `event_definition_registry.rs`, `event_schema_registry.rs`, `event_type_registry.rs`, `registry_lookup.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `registry_validation.rs`, `registry_versioning.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized Economic Event definitions
   ↓
Src Registry module boundary
   ↓
Read-only versioned registry
~~~

# Scalability

No semantic limit is imposed on valid registry records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by pinned source schema, scope and registered definition edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage inputs apart from live registry, use bounded streaming and only activate a fully verified approved snapshot.

# Errors

Use typed UnsupportedSchema / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `type_ref`, `schema_ref`, `snapshot_ref`, `scope`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Schema update and legacy interop (NotRun). Stage new registry edition with same number of definitions but one missing required source mapping; reject without mutating active pointer. Existing compatible records are decoded under original semantics; unknown mandatory meanings are not promoted into confirmed facts. Simulate loss after durable accepted snapshot activation and resolve original ID without double applying. In a synthetic composition fixture, import each previously qualified child (`event_definition_registry.rs`, `event_schema_registry.rs`, `event_type_registry.rs`, `registry_lookup.rs`, `registry_overlay.rs`, `registry_snapshot.rs`, `registry_validation.rs`, `registry_versioning.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
