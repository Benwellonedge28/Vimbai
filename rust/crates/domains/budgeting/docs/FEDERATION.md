# Federation

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3595), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Use versioned provider contract, external identity namespace, source cut and current audience to exchange authorized staged facts only.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Unmapped required data remains quarantined; foreign scope/revocation cannot confer local ownership or trigger effects. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns scoped multi-owner budget exchange.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/domains/budgeting/src/budget_register.rs:198` (`pub fn list_budgets<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {`): Budget register reads draw scoped owner records, separately from aggregate scenario outputs.

Revision 55 source observation at 2187ba166dcc (blob 84440cbc490d4d704c1b2a9d650bb053241be675): The design addresses budget federation.
Proposed qualified behavior: Receive remote read/attestation by Book scope, purpose and generation; transport acceptance cannot supersede local authority or eliminate a coverage gap.

Reconciliation rule: Federated listing metadata retains originating budget owner's identity and edition and cannot merge by display label or numeric equality.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
scoped multi-owner budget exchange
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

File-specific proposed acceptance (NotRun): Mock budget IDs A and B from different producers share title and planned amount; federated listing presents separate origins and never assumes identity.

Proposed acceptance IDs BPX11, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]