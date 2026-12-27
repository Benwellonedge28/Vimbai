# interoperability/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The register comes with the program and nobody has asked for a copy of it. A quantity is written with `formatting/quantity_format.rs` and `reference` in `derived/compound_unit.rs`.

<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `reference_data_mapping.rs`, `schema_version.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 923.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve source, exact encoded value and declared edition. Metadata integrity, migration compatibility and authority are separate checks; no fallback may fabricate evidence. Export the declared local interfaces: `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `reference_data_mapping.rs`, `schema_version.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `reference_data_mapping.rs`, `schema_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
governed measurement reference data
   ↓
Src Interoperability module boundary
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid interoperability public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Snapshot activation (NotRun). An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. In a synthetic composition fixture, import each previously qualified child (`canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `reference_data_mapping.rs`, `schema_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
