# Budget Optimisation

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3578), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Qualified solver evaluates authorized objective and exact feasible set; candidate is not authorized plan.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. Detect one-minimal-unit limit breach; no feasible recommendation without independent constraint check. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns optimizer proposals.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/domains/budgeting/src/scenario_budget.rs:88` (`pub fn analyze_scenarios(request: &ScenarioBudgetRequest) -> ScenarioBudgetOutput {`): The budget scenario module exposes a calculation returning scenario output from a typed request.

Revision 55 source observation at 2187ba166dcc (blob 68dd8d881937ad7d0d8da3908aacce55a66b8ae9): The design defines optimization separately from spend control.
Proposed qualified behavior: Return objectives, feasible set, solver/method version and conservation check; no recommendation commits or moves approved authority.

Reconciliation rule: Preserve each proposed scenario identity, input edition and independent constraint set; scenario score cannot substitute for owner adoption or plan approval.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
optimizer proposals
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

File-specific proposed acceptance (NotRun): Compute two mock scenario outputs with equal values but different assumptions; preserve both scenario IDs and mark no adopted plan without independent approval evidence.

Proposed acceptance IDs BPX01, BPX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]