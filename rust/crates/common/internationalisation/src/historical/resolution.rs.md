## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: one edition is held; keeping older editions waits for a second.

# Ownership

This file owns **resolution** for `internationalisation/historical`. Planned target `src/historical/resolution.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1956; no existing source is replaced.


Exact planned placement: [pinned master](../../INTERNATIONALISATION-DESIGN.md) at source line 1956; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Keep resolution candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

Reconciliation rule: Historical locale lookup uses the requested edition rather than latest installed content.

# Integration

```text
governed datasets and repeatable fixtures
   ↓
resolution
   ↓
historical and offline presentation readers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid resolution inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): At earlier edition E1 a label is A and E2 is B; query E1 and return A with edition tag.

Apply [I5](../../ACCEPTANCE-148.md#i5) once implemented. Assert resolution behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
