## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `registry/event_type_registry.rs`; the rest waits for a user that needs it.

<!-- Src Registry Overlays module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named overlays module interfaces, including `industry.rs`, `international.rs`, `national.rs`, `private.rs`. The pinned owner design declares `src/registry/overlays/mod.rs` at line 934.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `industry`, `international`, `national`, `organisation`, `private`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `industry.rs`, `international.rs`, `national.rs`, `private.rs`. Importing the group dispatches no work.

# Integration

~~~text
Qualified overlay publishers
   ↓
Src Registry Overlays module boundary
   ↓
Scope-aware economic definitions
~~~

# Scalability

No semantic limit is imposed on valid registry/overlays records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by pinned source schema, scope and registered definition edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage inputs apart from live registry, use bounded streaming and only activate a fully verified approved snapshot.

# Errors

Use typed UnsupportedSchema / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `base_ref`, `overlay_ref`, `scope`, `edition`, `precedence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Schema update and legacy interop (NotRun). Stage new registry edition with same number of definitions but one missing required source mapping; reject without mutating active pointer. Existing compatible records are decoded under original semantics; unknown mandatory meanings are not promoted into confirmed facts. Simulate loss after durable accepted snapshot activation and resolve original ID without double applying. In a synthetic composition fixture, import each previously qualified child (`industry.rs`, `international.rs`, `national.rs`, `private.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
