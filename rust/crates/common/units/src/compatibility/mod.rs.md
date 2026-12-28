# compatibility/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The older records hold a figure without a unit, and nothing here changes them. Each part of Vimbai moves to this crate in its own phase, and until then its figures mean what they meant before.

<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_report.rs`, `legacy_accounting_measure.rs`, `legacy_costing_quantity.rs`, `legacy_inventory_quantity.rs`, `legacy_invoice_quantity.rs`, `legacy_numeric_quantity.rs`, `legacy_unit_string.rs`, `migration_mapping.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 934.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve source, exact encoded value and declared edition. Metadata integrity, migration compatibility and authority are separate checks; no fallback may fabricate evidence. Export the declared local interfaces: `compatibility_report.rs`, `legacy_accounting_measure.rs`, `legacy_costing_quantity.rs`, `legacy_inventory_quantity.rs`, `legacy_invoice_quantity.rs`, `legacy_numeric_quantity.rs`, `legacy_unit_string.rs`, `migration_mapping.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `compatibility_report.rs`, `legacy_accounting_measure.rs`, `legacy_costing_quantity.rs`, `legacy_inventory_quantity.rs`, `legacy_invoice_quantity.rs`, `legacy_numeric_quantity.rs`, `legacy_unit_string.rs`, `migration_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed measurement reference data
   ↓
Src Compatibility interface composition
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid compatibility public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Snapshot activation (NotRun). An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. For this module, compare closure over `compatibility_report.rs`, `legacy_accounting_measure.rs`, `legacy_costing_quantity.rs`, `legacy_inventory_quantity.rs`, `legacy_invoice_quantity.rs`, `legacy_numeric_quantity.rs`, `legacy_unit_string.rs`, `migration_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
