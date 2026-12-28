## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: a newer list of places comes with a new program. A list loaded from a file waits for the same decision as signed lists of currencies.

<!-- Src Updates interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. The pinned owner design declares `src/updates/mod.rs` at line 1050.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Export the declared local interfaces: `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed sources and overlay owners
   ↓
Src Updates interface composition
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid updates public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Overlay migration (NotRun). Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. For this module, compare closure over `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
