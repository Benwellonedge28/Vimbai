## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: no CLDR data is bundled; the four languages held are Vimbai's own table until the source is chosen.

<!-- Internationalisation integrity metadata contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **integrity metadata** for `internationalisation/reference_data/validation`. Planned target `src/reference_data/validation/integrity_metadata.rs` appears in the pinned design at source line 1776; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Check integrity metadata without effects; identify the rejected element, compatible edition and reason before promotion.

# Integration

~~~text
governed datasets and repeatable fixtures
   ↓
Internationalisation integrity metadata contract
   ↓
historical and offline presentation readers
~~~

# Scalability

No semantic limit is imposed on valid integrity metadata inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Historical rendering (NotRun).** Concurrent readers retain their pinned editions during activation. A missing historical edition yields VersionUnavailable, and incomplete data never becomes ready. Verify the integrity metadata result tracks its own scoped evidence; an unavailable owner result stays unresolved.
