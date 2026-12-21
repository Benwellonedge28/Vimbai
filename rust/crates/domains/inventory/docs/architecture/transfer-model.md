# transfer model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 106\. Architecture documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3891) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Link origin issue, custody stages and destination acceptance by exact transfer ID and bounded quantity.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

5 split across receipts of 2+2 leaves 1 in transit; duplicate receipt does not reduce remainder.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 3891. Pinned inventory master lists docs/architecture/transfer-model.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Conserve original release into transit and separately accepted dispositions, including damage/missing; no operator status updates destination inventory. Reserve eligible origin then transfer to transit under source release; clear only exact eligible accepted/exception units at destination. Move available through transit to verified destination exactly once; pending custody is not receipt or inter-Book transfer.

Proposed acceptance (NotRun): Ten packs leave source, destination accepts seven and reports one damaged; leave two units unresolved, no inferred delivery.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns quantity and custody transfer lifecycle.

#### Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

#### Invariants

Revision 63 source observation at 2187ba166dcc (blob 803443195908213596f1128b17fdbf94e163b9be): The design describes intra-location and scoped transfer reasoning.

Proposed qualified behavior: Conserve original release into transit and separately accepted dispositions, including damage/missing; no operator status updates destination inventory.

Revision 61 source observation at 2187ba166dcc (blob 803443195908213596f1128b17fdbf94e163b9be): The pinned Inventory architecture names transfer-model separately.

Proposed qualified behavior: Reserve eligible origin then transfer to transit under source release; clear only exact eligible accepted/exception units at destination.

Revision 58 source observation at 2187ba166dcc (blob 803443195908213596f1128b17fdbf94e163b9be): The design distinguishes transfers from allocation.
Proposed qualified behavior: Move available through transit to verified destination exactly once; pending custody is not receipt or inter-Book transfer.

#### Integration

```text
authorized component, measurement or custody evidence
   ↓
quantity and custody transfer lifecycle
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

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

#### Testing

Proposed acceptance IDs DLX01, DLX09, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs STX03, STX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ASR02, ASR03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
