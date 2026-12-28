# integrity/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `registry/snapshots/snapshot_id.rs`.

# Ownership

This file owns **integrity public surface** for `units/integrity`. Planned target `src/integrity/mod.rs` appears in the [pinned design](../../UNITS-DESIGN.md) at source line 914; no existing source is replaced.

Exact planned placement: [pinned master](../../UNITS-DESIGN.md) at source line 914; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Preserve source, exact encoded value and declared edition. Metadata integrity, migration compatibility and authority are separate checks; no fallback may fabricate evidence. Export the declared local interfaces: `canonical_representation.rs`, `digest_reference.rs`, `integrity_report.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`. Imports are inert.

Reconciliation rule: Unit integrity read facade distinguishes typed source measurements and independently observed evidence grade without inferring valid authority from encoding shape. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `integrity_report.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`.

# Integration

```text
governed measurement reference data
   ↓
integrity public surface
   ↓
offline readers and compatibility gates
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid integrity public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): A unit descriptor parses but source evidence unavailable; report parseability and unresolved evidence grade.

Apply [U5](../../ACCEPTANCE-148.md#u5) once implemented. Assert integrity public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
