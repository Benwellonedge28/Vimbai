# Consolidated Budgeting

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3579), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Pin authorized entity set, comparable plan cuts, map and elimination authority.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Unmatched one-sided internal flow not eliminated or silently reclassified. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns roll-up cuts and distinct budgets.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/domains/budgeting/src/budget_register.rs:198` (`pub fn list_budgets<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {`): The register exposes scoped individual budgets independently of any consolidation calculation.

Revision 55 source observation at 2187ba166dcc (blob 3032cb26142b113a086f41a0cbef3b83389eeaad): The design specifies consolidation.
Proposed qualified behavior: Pin membership, local plan revisions and eligible eliminations; never treat consolidate as authority to modify constituent budgets.

Reconciliation rule: Retain member budget identity, revision and aggregation currency separately from proposed consolidation, with unqualified source coverage explicitly stated.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
roll-up cuts and distinct budgets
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

File-specific proposed acceptance (NotRun): Mock two member budget editions A and B with same nominal value and different currencies and absent conversion evidence; consolidate metadata lists both, combined value unavailable.

Proposed acceptance IDs BPX10, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]