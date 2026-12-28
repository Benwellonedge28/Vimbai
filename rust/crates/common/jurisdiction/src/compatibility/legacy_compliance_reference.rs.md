## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: Taxation, Compliance and Accounting still keep places as text, and move when their phase brings them here (P23).

<!-- Jurisdiction legacy compliance reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **legacy compliance reference** for `jurisdiction/compatibility`. Planned target `src/compatibility/legacy_compliance_reference.rs` appears in the pinned design at source line 1045; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve input, source, perspective and validity through encoding and migration. Transport or checksum verification does not qualify source authority. Compare original and resolved legacy compliance reference representations. Halt on semantic loss and retain original historic evidence.

# Integration

~~~text
governed sources and overlay owners
   ↓
Jurisdiction legacy compliance reference contract
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid legacy compliance reference inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Overlay migration (NotRun).** Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. Verify the legacy compliance reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
