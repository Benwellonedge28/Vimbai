## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: the register comes with the program, and nobody exchanges places with Vimbai as files yet.

<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `canonical_schema.rs`, `external_mapping.rs`, `reference_data_mapping.rs`, `schema_version.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 1029.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve input, source, perspective and validity through encoding and migration. Transport or checksum verification does not qualify source authority. Export the declared local interfaces: `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `reference_data_mapping.rs`, `schema_version.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `canonical_schema.rs`, `external_mapping.rs`, `reference_data_mapping.rs`, `schema_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
governed sources and overlay owners
   ↓
Src Interoperability module boundary
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid interoperability public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Overlay migration (NotRun). Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. In a synthetic composition fixture, import each previously qualified child (`canonical_schema.rs`, `external_mapping.rs`, `reference_data_mapping.rs`, `schema_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
