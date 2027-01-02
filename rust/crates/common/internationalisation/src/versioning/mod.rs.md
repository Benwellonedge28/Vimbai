## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: the register carries its edition, `BUNDLED_EDITION`.

<!-- Src Versioning interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `algorithm_version.rs`, `catalogue_version.rs`, `change_classification.rs`, `cldr_version.rs`, `dataset_version.rs`, `migration_contract.rs`, `schema_version.rs`, `unicode_version.rs`. The pinned owner design declares `src/versioning/mod.rs` at line 1935.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Export the declared local interfaces: `algorithm_version.rs`, `catalogue_version.rs`, `change_classification.rs`, `cldr_version.rs`, `compatibility.rs`, `dataset_version.rs`, `migration_contract.rs`, `schema_version.rs`, `unicode_version.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `algorithm_version.rs`, `catalogue_version.rs`, `change_classification.rs`, `cldr_version.rs`, `dataset_version.rs`, `migration_contract.rs`, `schema_version.rs`, `unicode_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed datasets and repeatable fixtures
   ↓
Src Versioning interface composition
   ↓
historical and offline presentation readers
~~~

# Scalability

No semantic limit is imposed on valid versioning public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Historical rendering (NotRun). Concurrent readers retain their pinned editions during activation. A missing historical edition yields VersionUnavailable, and incomplete data never becomes ready. For this module, compare closure over `algorithm_version.rs`, `catalogue_version.rs`, `change_classification.rs`, `cldr_version.rs`, `dataset_version.rs`, `migration_contract.rs`, `schema_version.rs`, `unicode_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
