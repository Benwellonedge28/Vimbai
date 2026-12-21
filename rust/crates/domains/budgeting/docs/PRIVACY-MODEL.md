# Privacy Model

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3589), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Specify field classification, authorized audiences, artifact custody, retention and explicit unavailable projections; separate control metadata from raw evidence.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Denied audience sees no withheld content through aggregate, logs or UI, and lifecycle/tombstone cannot silently restore permission. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/budgeting/docs/PRIVACY-MODEL.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/budgeting/docs/PRIVACY-MODEL.md#L8).

Observed source: Pinned narrative explicitly separates control metadata and raw evidence under Budgeting ownership.

Required boundary: Expose only admitted opaque budget artifact, source cutoff and supplied review/classification records in the catalogue; excluded content and incomplete coverage are not zero values, and read metadata never grants data access or performs expenditure.

**File-specific proposed acceptance (NotRun):** Two synthetic budget-report descriptors have equal displayed totals but distinct source cuts and admitted coverage metadata; one withheld marker remains distinct from a missing marker and no underlying protected records are shown.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns visibility and data minimization.

## Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

## Invariants

Revision 55 source observation at 2187ba166dcc (blob 2024ff03c8ff2ed77e432a627996cbd7c19dcf55): The design includes a separate privacy model.
Proposed qualified behavior: Apply tenant and Book scope before reads or cohort counting and recheck before any delivery; reject without revealing identifiers or numbers.

## Integration

```text
authorized plan, forecast or actual observations
   ↓
visibility and data minimization
   ↓
qualified planning and reporting consumers
```

## Scalability

No semantic limit is imposed on qualified budget lines, input buckets or revisions. Apply explicit budgets and never silently truncate.

## Determinism

Pin approved revisions, units, method and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

## Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

## Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

## Testing

Proposed acceptance IDs BPX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
