# Continuous Budgeting

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3572), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Evaluate qualified observations at named horizon and append explicit authorized successor decisions.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Late samples may affect new plan, not prior immutable approved schedule. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns rolling review and rebasing.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob 354fc5fec392c1eb106e89a7589605e1c885e19e): Continuous Budgeting is specified separately.
Proposed qualified behavior: Rebase active projections against pinned input cuts; make a new approved baseline only after authority confirms that exact plan, never implicitly from updates.

Observed pinned source `rust/crates/domains/budgeting/src/rolling_forecast.rs:147` (`pub fn list_forecasts(`): Stored forecast listing accepts an optional metric filter and reads an existing list of forecast records.

Reconciliation rule: Rolling forecast history retains each immutable cited edition with metric and input snapshot; listing a later forecast cannot overwrite earlier model provenance.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
rolling review and rebasing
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

File-specific proposed acceptance (NotRun): Synthetic forecast F1 uses snapshot A, F2 uses B; historical reader keeps both and identifies F1 input A after F2 is available.

Proposed acceptance IDs BPX01, BPX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
