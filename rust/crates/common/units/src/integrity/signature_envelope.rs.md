# integrity/signature_envelope.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The register comes with the program and is not sent by anybody.

# Ownership

This file owns **signature envelope** for `units/integrity`. Planned target `src/integrity/signature_envelope.rs` appears in the [pinned design](../../UNITS-DESIGN.md) at source line 918; no existing source is replaced.

Exact planned placement: [pinned master](../../UNITS-DESIGN.md) at source line 918; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Preserve source, exact encoded value and declared edition. Metadata integrity, migration compatibility and authority are separate checks; no fallback may fabricate evidence. Carry signature envelope as a typed element of the integrity boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Measurement reference-envelope metadata retains source dataset edition and opaque evidence-result id independently of encoded amount.

# Integration

```text
governed measurement reference data
   ↓
signature envelope
   ↓
offline readers and compatibility gates
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid signature envelope inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two unit records share label U but evidence references differ; retain exact source editions and distinct grades.

Apply [U5](../../ACCEPTANCE-148.md#u5) once implemented. Assert signature envelope behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
