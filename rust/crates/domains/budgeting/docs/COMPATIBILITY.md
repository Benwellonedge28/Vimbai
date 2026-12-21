# Compatibility

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3598), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Distinguish supported existing semantics from proposed mode; version breaking changes and preserve ability to read historic scoped representation.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Reproduce named legacy read/view with approved data. Stale and unknown evidence can't replace an exact old commitment or safe refusal. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns legacy budgeting translation.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob 80287dec78128a258e73af8e1868c843dba9f9a4): The design preserves current budgeting behavior across new paths.
Proposed qualified behavior: Keep defaults and legacy shape stable; explicit status/receipt validates plan edition, forecast actuals and new rights without retroactively upgrading existing rows.

Observed pinned source `rust/crates/domains/budgeting/src/master_budget.rs:79` (`pub fn create_budget(payload: &Value) -> Result<Value, StoreError> {`): Legacy master budget input synthesizes an actual value when an account has no actual amount.

Reconciliation rule: Compatibility result and independently recorded expenditure remain separate evidence classes; retain original missing actual rather than promoting a synthesized value.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
legacy budgeting translation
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

File-specific proposed acceptance (NotRun): Synthetic budget account A has no actual value; legacy output remains explicitly estimated and qualified record view reports missing actual.

Proposed acceptance IDs BPX01, BPX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
