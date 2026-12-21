# Consistency Model

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3512), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Assign one authoritative order revision and separately match equipment configuration, assigned provider and expected work evidence.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Concurrent completion and reassignment compare expected revisions; no conflicting final state or duplicate work effect. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [MAINTENANCE-DESIGN.md](../../MAINTENANCE-DESIGN.md) line 3512. Pinned maintenance master lists docs/architecture/consistency-model.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Commit unique trigger identity against equipment and meter generation; resuming unknown does not run a second intervention or erase completed observations.

Proposed acceptance (NotRun): A copier administrative service trigger is replayed after lost response; preserve original candidate identity without second intervention.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns work-order consistency and trigger uniqueness.

#### Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 6c6a3a6caa6091b769c41760a292feca0e30def6): The design has a maintenance consistency model.
Proposed qualified behavior: Commit unique trigger identity against equipment and meter generation; resuming unknown does not run a second intervention or erase completed observations.

#### Integration

```text
authorized component, measurement or custody evidence
   ↓
work-order consistency and trigger uniqueness
   ↓
qualified asset, inventory or accounting consumers
```

#### Scalability

No semantic limit is imposed on qualified components or history. Use explicit budgets, continuation and no silent truncation.

#### Determinism

Pin version, unit, policy, effective dates and stable ordering.

#### Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

#### Errors

Distinguish incomplete, unknown, refused and stale authority.

#### Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

#### Testing

Proposed acceptance IDs ASR02, ASR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
