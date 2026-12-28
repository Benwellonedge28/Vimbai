# registry/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `builder.rs`, `catalogue.rs`, `lookup.rs`, `pagination.rs`, `query.rs`, `reader.rs`, `registration.rs`, `registry.rs`. The pinned owner design declares `src/registry/mod.rs` at line 783.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Stage complete validated immutable snapshots. Scope overlays and preserve old editions; qualified conflicts block activation without replacing the active snapshot. Export the declared local interfaces: `builder.rs`, `catalogue.rs`, `federation/`, `indexes/`, `lookup.rs`, `overlay/`, `pagination.rs`, `query.rs`, `reader.rs`, `registration.rs`, `registry.rs`, `snapshots/`. Imports are inert. Expose each previously verified child interface only in its declared role: `builder.rs`, `catalogue.rs`, `lookup.rs`, `pagination.rs`, `query.rs`, `reader.rs`, `registration.rs`, `registry.rs`. Importing the group dispatches no work.

# Integration

~~~text
governed measurement reference data
   ↓
Src Registry module boundary
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid registry public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Snapshot activation (NotRun). An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. In a synthetic composition fixture, import each previously qualified child (`builder.rs`, `catalogue.rs`, `lookup.rs`, `pagination.rs`, `query.rs`, `reader.rs`, `registration.rs`, `registry.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
