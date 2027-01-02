## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: Taxation, Compliance and Accounting still keep places as text, and move when their phase brings them here (P23).

<!-- Legacy authority name scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **legacy authority name** for `jurisdiction/compatibility`. Planned target `src/compatibility/legacy_authority_name.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 1043; no existing source is replaced. The pinned owner design declares `src/compatibility/legacy_authority_name.rs` at line 1043.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Preserve input, source, perspective and validity through encoding and migration. Transport or checksum verification does not qualify source authority. Compare original and resolved legacy authority name representations. Halt on semantic loss and retain original historic evidence.

# Integration

~~~text
governed sources and overlay owners
   ↓
Legacy authority name scoped evidence
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid legacy authority name inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Two archive authority records display Council. Preserve unresolved legacy label and both scoped candidates; a typed alias with one register and edition selects only the matching record.
