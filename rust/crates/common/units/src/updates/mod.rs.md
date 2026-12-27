# updates/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The size of a kilogram does not change between versions of Vimbai, so units are not updated from a file. Units of a business are its own records.

<!-- Src Updates interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. The pinned owner design declares `src/updates/mod.rs` at line 945.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Stage complete validated immutable snapshots. Scope overlays and preserve old editions; qualified conflicts block activation without replacing the active snapshot. Export the declared local interfaces: `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed measurement reference data
   ↓
Src Updates interface composition
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid updates public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Snapshot activation (NotRun). An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. For this module, compare closure over `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
