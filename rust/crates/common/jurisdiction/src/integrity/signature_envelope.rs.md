## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: signed lists of places wait for the owner's decision on who signs reference data, the same question as for currencies.

# Ownership

This file owns **signature envelope** for `jurisdiction/integrity`. Planned target `src/integrity/signature_envelope.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 1023; no existing source is replaced.

Exact planned placement: [pinned master](../../JURISDICTION-DESIGN.md) at source line 1023; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Preserve input, source, perspective and validity through encoding and migration. Transport or checksum verification does not qualify source authority. Carry signature envelope as a typed element of the integrity boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Jurisdiction catalogue evidence-envelope metadata retains opaque external reference and edition without interpreting legal applicability.

# Integration

```text
governed sources and overlay owners
   ↓
signature envelope
   ↓
offline and migration consumers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid signature envelope inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture catalogue reference J version 2 has evidence E scoped to version 1; show earlier evidence metadata and unknown current grade.

Apply [J4](../../ACCEPTANCE-148.md#j4) once implemented. Assert signature envelope behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
