# Architecture

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3550), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Model authored intent, qualification, independent effect and read projection as separate boundaries. Identify owning store and external references with pinned scope/cut.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Prove an admitted candidate may exist without effect. Two owners cannot publish the same responsibility in one scope. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns budget ownership and storage architecture.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob d556f223ece9c4d7c14c06929cbe4a1dbcb4fa26): The design has a dedicated architecture contract.
Proposed qualified behavior: Use typed command, committed outcome and projection ports via Safe Rust. Read projections cannot enforce funding; only scoped owner transactions can.

Observed pinned source `rust/crates/domains/budgeting/src/lib.rs:23` (`pub mod budget_register;`): Domain root exposes budget register alongside separate activity, forecasting, profit and scenario modules.

Reconciliation rule: Budget register records and derived scenario projections retain distinct type identities even where display labels and numeric fields coincide.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
budget ownership and storage architecture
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

File-specific proposed acceptance (NotRun): Synthetic budget record R and scenario projection S both show 20 units; preserve the two typed references instead of merging R and S.

Proposed acceptance IDs BPX02, BPX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
