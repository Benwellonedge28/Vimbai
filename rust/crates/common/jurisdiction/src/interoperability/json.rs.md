## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: the register comes with the program, and nobody exchanges places with Vimbai as files yet.

<!-- Json scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **json** for `jurisdiction/interoperability`. Planned target `src/interoperability/json.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 1035; no existing source is replaced. The pinned owner design declares `src/interoperability/json.rs` at line 1035.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Preserve input, source, perspective and validity through encoding and migration. Transport or checksum verification does not qualify source authority. Carry json as a typed element of the interoperability boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
governed sources and overlay owners
   ↓
Json scoped evidence
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid json inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Round-trip classification code 012 as an exact string with explicit source edition. Unknown effective date remains absent or explicitly unqualified and doesn't become a default date.
