# Budget Approvals

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3569), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Bind approval to digest, permitted bounds, scope and approver separation/current policy.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Edited funding lines need separate review; old scope/approval cannot be replayed. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns approval against immutable revision.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob f885b182ad5a8d49e498fd38b7bc7d5bdd019146): The design identifies budget approval as a named operation.
Proposed qualified behavior: Compare exact revision and approver entitlement at commit; approved plan remains immutable when a draft changes and approval receipt uses stable ID.

Observed pinned source `rust/crates/domains/budgeting/src/activity_based_budget.rs:161` (`pub fn approve_budget(`): Current activity budget routine stores an approved status label against a budget identifier.

Reconciliation rule: Historical approval display must retain the budget edition and independently recorded approval reference; a local status label alone cannot qualify evidence for a changed edition.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
approval against immutable revision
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

File-specific proposed acceptance (NotRun): Synthetic budget B revision 1 has recorded status approved but no independent reference; B revision 2 is newer and both remain distinguishable, approval evidence unresolved.

Proposed acceptance IDs BPX01, BPX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
