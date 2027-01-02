## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The register: one edition, checked as a whole and never changed after.

<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `catalogue.rs`, `lookup.rs`, `pagination.rs`, `query.rs`, `registration.rs`, `registry.rs`, `registry_builder.rs`, `registry_reader.rs`. The pinned owner design declares `src/registry/mod.rs` at line 925.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Export the declared local interfaces: `catalogue.rs`, `federation/`, `indexes/`, `lookup.rs`, `overlays/`, `pagination.rs`, `query.rs`, `registration.rs`, `registry.rs`, `registry_builder.rs`, `registry_reader.rs`, `snapshots/`. Imports are inert. Expose each previously verified child interface only in its declared role: `catalogue.rs`, `lookup.rs`, `pagination.rs`, `query.rs`, `registration.rs`, `registry.rs`, `registry_builder.rs`, `registry_reader.rs`. Importing the group dispatches no work.

# Integration

~~~text
governed sources and overlay owners
   ↓
Src Registry module boundary
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid registry public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Overlay migration (NotRun). Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. In a synthetic composition fixture, import each previously qualified child (`catalogue.rs`, `lookup.rs`, `pagination.rs`, `query.rs`, `registration.rs`, `registry.rs`, `registry_builder.rs`, `registry_reader.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
