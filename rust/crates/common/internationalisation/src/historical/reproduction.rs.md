## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: one edition is held; keeping older editions waits for a second.

<!-- Reproduction in internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the reproduction rule and qualification boundary within historical. The pinned owner design declares `src/historical/reproduction.rs` at line 1957.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Compare original and resolved reproduction representations. Halt on semantic loss and retain original historic evidence. With old edition A rendering separator comma and new edition B rendering dot, historical replay of A retains comma and canonical numeric value.

# Integration

~~~text
governed datasets and repeatable fixtures
   ↓
Reproduction in internationalisation
   ↓
historical and offline presentation readers
~~~

# Scalability

No semantic limit is imposed on valid reproduction inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** With old edition A rendering separator comma and new edition B rendering dot, historical replay of A retains comma and canonical numeric value.
