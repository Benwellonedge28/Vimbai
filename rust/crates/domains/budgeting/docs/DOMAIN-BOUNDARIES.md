# Domain Boundaries

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3551), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Map exact owned resources, delegated facts and consumers to versioned qualified interfaces; a read dependency does not transfer write authority.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Use a synthetic call to each boundary and independently inspect adjacent stores; owner-ineligible changes must leave both original evidence and state intact. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns Budgeting's owners and ports.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob abdc390df1472ea9c6346f66efb515e1e4b3ea44): The owner contract separates plans from actuals, account authorization and expenditure.
Proposed qualified behavior: Budgeting consumes receipts and cut attestations; mandate each authority validates its own scope and cannot borrow another owner's state label.

Observed pinned source `rust/crates/domains/budgeting/src/budget_register.rs:208` (`pub fn get_budget<G: Graph + ?Sized>(`): Budget lookup retrieves one persisted budget and converts it into its published response shape.

Reconciliation rule: Budget record lookup returns plan metadata and source identity, not independent evidence of financial commitment or settlement.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
Budgeting's owners and ports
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

File-specific proposed acceptance (NotRun): Synthetic retrieval finds budget B with a planned amount and no ledger receipt; qualified view reports plan only, no actual expenditure recorded.

Proposed acceptance IDs BPX03, BPX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
