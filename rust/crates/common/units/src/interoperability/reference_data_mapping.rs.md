# interoperability/reference_data_mapping.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The register comes with the program and nobody has asked for a copy of it. A quantity is written with `formatting/quantity_format.rs` and `reference` in `derived/compound_unit.rs`.

<!-- Units reference data mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **reference data mapping** for `units/interoperability`. Planned target `src/interoperability/reference_data_mapping.rs` appears in the pinned design at source line 931; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve source, exact encoded value and declared edition. Metadata integrity, migration compatibility and authority are separate checks; no fallback may fabricate evidence. Keep reference data mapping candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

# Integration

~~~text
governed measurement reference data
   ↓
Units reference data mapping contract
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid reference data mapping inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Snapshot activation (NotRun).** An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. Verify the reference data mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
