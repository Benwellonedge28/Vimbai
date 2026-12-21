# custody model

**Batch 071 implementation handoff reconciliation.** Track exact per-owner lots and held, accepted, sold, returned or quarantined states; do not infer ownership from possession or location. See [operation contracts](../../../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 106\. Architecture documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3897) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Track exact holder, location and verified handover separately from financial control.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Dispatch without carrier acceptance leaves custody handoff unresolved.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 3897. Pinned inventory master lists docs/architecture/custody-model.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Bind authorised origin and destination scopes with observed units and condition, never assume legal risk or financial rights from transit. Require sender and receiver handoff with authorization and versioned location; cash proceeds and ownership do not follow automatically.

Proposed acceptance (NotRun): A box of pencils is observed in store B while custody receipt still cites A; title and custody remain unresolved independently.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns evidenced holding changes.

#### Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

#### Invariants

Revision 63 source observation at 2187ba166dcc (blob 5b2f526ce7215c5e099c810b1d4bb76df47c0846): The design documents custody independent of title.

Proposed qualified behavior: Bind authorised origin and destination scopes with observed units and condition, never assume legal risk or financial rights from transit.

Revision 58 source observation at 2187ba166dcc (blob 5b2f526ce7215c5e099c810b1d4bb76df47c0846): Inventory has a separate custody design.
Proposed qualified behavior: Require sender and receiver handoff with authorization and versioned location; cash proceeds and ownership do not follow automatically.

#### Integration

```text
authorized component, measurement or custody evidence
   ↓
evidenced holding changes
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

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

#### Testing

Proposed acceptance IDs DLX06, DLX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ASR03, ASR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
