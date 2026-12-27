# registry/registry.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The register. It cannot be changed once it is built. The kilogram is made from the gram when it is asked for.

| Rule | Where it is tested |
| --- | --- |
| The tables agree with each other | every test that uses `bundled` |

<!-- Units registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **registry** for `units/registry`. Planned target `src/registry/registry.rs` appears in the pinned design at source line 784; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Stage complete validated immutable snapshots. Scope overlays and preserve old editions; qualified conflicts block activation without replacing the active snapshot. Carry registry as a typed element of the registry boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
governed measurement reference data
   ↓
Units registry contract
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid registry inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Snapshot activation (NotRun).** An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. Verify the registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.
