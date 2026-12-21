# Master Budgeting

**Batch 078 implementation handoff reconciliation.** Do not promote or rewrite a baseline implicitly when publishing a scenario. See [operation contracts](../../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** A project envelope keys authority by Book, project, fund, line, period and currency; holds and qualified actuals consume authority without constituting Ledger posting. See [operation contracts](../../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** budgeting. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L3558), pinned Git blob 3f19b2915e039ba0c4ebb6abfd78b304439bc101. [Reconciled master](../BUDGETING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Compose exact child plan revisions and assigned time windows, with reconciliation of transfers.

## Authority and qualified outcomes

Budgeting owns versioned plans, constraints and forecasts, not actuals, account authorization or expenditure execution. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Budgeting P1: approved baseline USD 100 and a separately sourced actual at a frozen authorized cut. One outdated/unqualified child prevents complete approval; not replaced by latest silently. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Implementation upgrade

A qualified master budget composes exact scoped children using their independent version and coverage records. Financial statement equality alone cannot resolve a missing child or turn projected adjustments into member Book actuals.

## Proposed acceptance (NotRun)

Offer one sales subplan USD100 with valid scope and a missing operating plan. Return known sales and label combined master view incomplete. Match both authorized versions and preserve two child identities without a member ledger change.
