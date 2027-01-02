## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: a newer list of places comes with a new program. A list loaded from a file waits for the same decision as signed lists of currencies.

<!-- Jurisdiction update manifest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **update manifest** for `jurisdiction/updates`. Planned target `src/updates/update_manifest.rs` appears in the pinned design at source line 1052; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Validate the entire update manifest candidate before promotion. An incomplete candidate cannot publish a canonical entry.

# Integration

~~~text
governed sources and overlay owners
   ↓
Jurisdiction update manifest contract
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid update manifest inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Overlay migration (NotRun).** Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. Verify the update manifest result tracks its own scoped evidence; an unavailable owner result stays unresolved.
