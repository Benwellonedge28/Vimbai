# dispatch model

**Batch 075 implementation handoff reconciliation.** Conserve quantities across disjoint states; a planned return or carrier update does not restore source stock. See [operation contracts](../../../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 106\. Architecture documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3890) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Freeze the authorized package, exact quantity and destination at dispatch; record handover separately from delivery.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A carrier acknowledgment preserves dispatched 5 and received remains unverified.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 3890. Pinned inventory master lists docs/architecture/dispatch-model.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Use scoped permission and current stock reservation/condition before release, require durable receipt and independent carrier confirmation. Authorized source release moves exact positions to transit, not qualified receipt at destination nor invoice payment.

Proposed acceptance (NotRun): Stationery dispatch has departure status but lacks durable receipt and carrier confirmation; treat dispatch as unconfirmed.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns dispatch commitment receipts.

#### Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

#### Invariants

Revision 63 source observation at 2187ba166dcc (blob a467b223520a0b7bd20df8cb5fab1bafe3ea8e8a): Inventory documents dispatch separately from receipt and transfer.

Proposed qualified behavior: Use scoped permission and current stock reservation/condition before release, require durable receipt and independent carrier confirmation.

Revision 61 source observation at 2187ba166dcc (blob a467b223520a0b7bd20df8cb5fab1bafe3ea8e8a): The pinned Inventory architecture names dispatch-model separately.
Proposed qualified behavior: Authorized source release moves exact positions to transit, not qualified receipt at destination nor invoice payment.

#### Integration

```text
authorized scoped stock and receipt evidence
   ↓
dispatch commitment receipts
   ↓
qualified movement, custody or reporting consumers
```

#### Scalability

No semantic limit is imposed on qualified stock positions or history. Apply explicit budgets and never silently truncate.

#### Determinism

Pin stable identity, version, eligibility, units and ordering.

#### Resource safety

Use Safe Rust, exact checked quantities, bounded reads and scoped cancellation.

#### Errors

Distinguish invalid, incomplete, unauthorized, conflict and unknown outcome.

#### Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

#### Testing

Proposed acceptance IDs DLX02, DLX04, DLX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs STX03, STX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
