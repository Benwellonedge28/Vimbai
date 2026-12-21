# TRANSPORT INTEGRATION

**Batch 075 implementation handoff reconciliation.** Track qualified movements by physical owner and location; distinguish dispatch in transit, acceptance, origin return and loss review. See [operation contracts](../../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3819) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Associate scoped carrier custody event and verified handover with transfer identity.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Dispatch tracking success cannot replace consignee receipt of exact quantity.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../INVENTORY-DESIGN.md) line 3819. Pinned inventory master lists docs/TRANSPORT_INTEGRATION.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Reconcile source release and separately verified custody/receipt at destination, keep operational transport and rights distinct from Inventory positions.

Proposed acceptance (NotRun): Ten notebook packs depart with source release receipt, seven destination units independently accepted; leave three unresolved.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns Inventory to Transport movement evidence relationship.

#### Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

#### Invariants

Revision 63 source observation at 2187ba166dcc (blob 666fbece4a45794ec18116b2ded2e0f378f1a015): Inventory has a dedicated Transport integration design.
Proposed qualified behavior: Reconcile source release and separately verified custody/receipt at destination, keep operational transport and rights distinct from Inventory positions.

#### Integration

```text
authorized shipment, custody or receipt evidence
   ↓
Inventory to Transport movement evidence relationship
   ↓
qualified transport, stock or commercial consumers
```

#### Scalability

No semantic limit is imposed on eligible shipments, legs or records. Use explicit resource budgets and resumable continuations.

#### Determinism

Pin stable identity, authority/version and actual temporal basis.

#### Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

#### Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

#### Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

#### Testing

Proposed acceptance IDs DLX01, DLX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
