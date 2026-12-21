# Testing

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3600), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Plan exact synthetic control and contrast with independent owner proof, named build/profile, cut and permitted observations.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Required invalidation cases rerun when relevant contract changes; missing fixture is NotRun or Blocked, not pass. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns budget fixture contracts.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob f2694ab6f8ee1f2a20b8a228ac33ee4e21476dcc): The design specifies verification as part of Budgeting.
Proposed qualified behavior: Record test build, fixture scope, backend and authenticated evidence; compare two concurrent reservations and lost-response retry at durable seam.

Observed pinned source `rust/crates/domains/budgeting/src/sensitivity_analysis.rs:163` (`pub fn list_analyses(`): Existing sensitivity result list filters company records without presenting a test execution receipt.

Reconciliation rule: Keep static design checks, synthetic scenario fixtures and actual execution results separate; an available result record is not a test pass.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
budget fixture contracts
   ↓
qualified planning and reporting consumers
```

# Scalability

No semantic limit is imposed on qualified budget lines, input buckets or revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Synthetic fixture manifest references existing analysis A and has status NotRun; review does not mark it Pass based solely on finding A.

Proposed acceptance IDs BPX02, BPX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
