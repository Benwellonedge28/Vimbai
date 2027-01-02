## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Src Registry Overlays module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named overlays module interfaces, including `industry.rs`, `international.rs`, `national.rs`, `organisation.rs`, `private.rs`. The pinned owner design declares `src/registry/overlays/mod.rs` at line 1245.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `industry`, `international`, `national`, `organisation`, `private`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal. Expose each previously verified child interface only in its declared role: `industry.rs`, `international.rs`, `national.rs`, `organisation.rs`, `private.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized scope-specific extensions
   ↓
Src Registry Overlays module boundary
   ↓
Overlay qualification
~~~

# Scalability

No semantic limit is imposed on valid registry/overlays records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by snapshot edition, source namespace and stable compatible mapping. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged data without changing current reader versions; use bounded safe decoding and resumable checks.

# Errors

Use typed SchemaUnsupported / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `overlay_ref`, `scope`, `base_ref`, `edition`, `precedence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Versioned mapping and staging (NotRun). Import two matching total counts but assign one contract to wrong stable party and wrong clause edition. Block cutover despite valid format/checksum. Preserve original adapter output while classifying new results independently. Inject interruption before and after one authorized registry pointer update; recover exact original outcome without reactivating or mutating old snapshots. In a synthetic composition fixture, import each previously qualified child (`industry.rs`, `international.rs`, `national.rs`, `organisation.rs`, `private.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
