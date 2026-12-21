# valuation operations

**Batch 064 implementation handoff reconciliation.** Pin original and successor cuts, support explicit compensating adjustments, and refuse ambiguous lot or return lineage. See [operation contracts](../../../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 109\. Operations and verification documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L4108) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Choose approved valuation method and qualified exact layers at close, returning a separately reconciled proposal.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Incomplete layers block valuation without altering movement history.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 4108. Pinned inventory master lists docs/operations/valuation-operations.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Persist version and fully qualified population with observed independent owner evidence; retain calculation results without claiming all classes accounted for.

Proposed acceptance (NotRun): Two stationery classes total USD 50 but one input population lacks complete receipts; retain calculation, report incomplete qualification.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns measurement execution evidence.

#### Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 5a23f9df610e012e208f9d32f9a979101e052b55): The design has dedicated procedures for valuation operations.
Proposed qualified behavior: Persist version and fully qualified population with observed independent owner evidence; retain calculation results without claiming all classes accounted for.

#### Integration

```text
authorized component, measurement or custody evidence
   ↓
measurement execution evidence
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

Proposed acceptance IDs ASR06, ASR16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
