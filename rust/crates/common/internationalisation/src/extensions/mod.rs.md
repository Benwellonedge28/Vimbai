## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: a business cannot add its own language yet; `LocaleRegistry::build` takes any list when it can.

<!-- Src Extensions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility.rs`, `inheritance.rs`, `language_extension.rs`, `locale_extension.rs`, `numbering_extension.rs`, `resolution.rs`, `terminology_extension.rs`. The pinned owner design declares `src/extensions/mod.rs` at line 1889.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Export the declared local interfaces: `compatibility.rs`, `inheritance.rs`, `language_extension.rs`, `locale_extension.rs`, `manifest.rs`, `numbering_extension.rs`, `resolution.rs`, `terminology_extension.rs`, `validation/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `compatibility.rs`, `inheritance.rs`, `language_extension.rs`, `locale_extension.rs`, `numbering_extension.rs`, `resolution.rs`, `terminology_extension.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed datasets and repeatable fixtures
   ↓
Src Extensions interface composition
   ↓
historical and offline presentation readers
~~~

# Scalability

No semantic limit is imposed on valid extensions public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Historical rendering (NotRun). Concurrent readers retain their pinned editions during activation. A missing historical edition yields VersionUnavailable, and incomplete data never becomes ready. For this module, compare closure over `compatibility.rs`, `inheritance.rs`, `language_extension.rs`, `locale_extension.rs`, `numbering_extension.rs`, `resolution.rs`, `terminology_extension.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
