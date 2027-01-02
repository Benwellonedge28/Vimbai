## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `registry/event_type_registry.rs`; the rest waits for a user that needs it.

<!-- Src Registry Indexes module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named indexes module interfaces, including `classification_index.rs`, `event_type_index.rs`, `namespace_index.rs`, `schema_version_index.rs`. The pinned owner design declares `src/registry/indexes/mod.rs` at line 927.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `classification_index`, `event_type_index`, `namespace_index`, `schema_version_index`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `classification_index.rs`, `event_type_index.rs`, `namespace_index.rs`, `schema_version_index.rs`. Importing the group dispatches no work.

# Integration

~~~text
Qualified registry snapshot
   ↓
Src Registry Indexes module boundary
   ↓
Structural lookups
~~~

# Scalability

No semantic limit is imposed on valid registry/indexes records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by pinned source schema, scope and registered definition edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage inputs apart from live registry, use bounded streaming and only activate a fully verified approved snapshot.

# Errors

Use typed UnsupportedSchema / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `snapshot_ref`, `index_kind`, `key`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Schema update and legacy interop (NotRun). Stage new registry edition with same number of definitions but one missing required source mapping; reject without mutating active pointer. Existing compatible records are decoded under original semantics; unknown mandatory meanings are not promoted into confirmed facts. Simulate loss after durable accepted snapshot activation and resolve original ID without double applying. In a synthetic composition fixture, import each previously qualified child (`classification_index.rs`, `event_type_index.rs`, `namespace_index.rs`, `schema_version_index.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
