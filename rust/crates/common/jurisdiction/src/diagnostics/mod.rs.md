## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: the register refuses what is wrong instead of reporting on it.

<!-- Src Diagnostics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `coverage_report.rs`, `integrity_status.rs`, `registry_health.rs`, `relationship_consistency.rs`, `temporal_consistency.rs`, `unresolved_claims.rs`. The pinned owner design declares `src/diagnostics/mod.rs` at line 1063.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve input, source, perspective and validity through encoding and migration. Transport or checksum verification does not qualify source authority. Export the declared local interfaces: `coverage_report.rs`, `diagnostic.rs`, `integrity_status.rs`, `registry_health.rs`, `relationship_consistency.rs`, `temporal_consistency.rs`, `unresolved_claims.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `coverage_report.rs`, `integrity_status.rs`, `registry_health.rs`, `relationship_consistency.rs`, `temporal_consistency.rs`, `unresolved_claims.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed sources and overlay owners
   ↓
Src Diagnostics interface composition
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid diagnostics public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Overlay migration (NotRun). Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. For this module, compare closure over `coverage_report.rs`, `integrity_status.rs`, `registry_health.rs`, `relationship_consistency.rs`, `temporal_consistency.rs`, `unresolved_claims.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
