# receiving model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 106\. Architecture documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3884) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Validate delivered quantity against expected source order and separately retain discrepancy.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Receipt 8 for order 10 yields 8 observed and 2 unmatched; never invent remainder.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INVENTORY-DESIGN.md](../../INVENTORY-DESIGN.md) line 3884. Pinned inventory master lists docs/architecture/receiving-model.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Track precise partial and rejected units with stock owner proof. Stale shipment scan or missing manifest is not eligible stock. Prerequisites include typed order line, event/warehouse scope and exact packaging revision; no unverified receipt is saleable.

Proposed acceptance (NotRun): A delivery lists twelve notebook packs, nine accepted and one rejected; note remaining two unresolved.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns expected purchase, receipt and acceptance boundaries.

#### Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

#### Invariants

Revision 63 source observation at 2187ba166dcc (blob e713a59ee8bd40647d4c98224a633c104b2d66d8): Receiving has a dedicated Inventory design.

Proposed qualified behavior: Track precise partial and rejected units with stock owner proof. Stale shipment scan or missing manifest is not eligible stock.

Revision 61 source observation at 2187ba166dcc (blob e713a59ee8bd40647d4c98224a633c104b2d66d8): The pinned Inventory architecture names receiving-model separately.
Proposed qualified behavior: Prerequisites include typed order line, event/warehouse scope and exact packaging revision; no unverified receipt is saleable.

#### Integration

```text
authorized scoped stock and receipt evidence
   ↓
expected purchase, receipt and acceptance boundaries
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

Proposed acceptance IDs DLX01, DLX03, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs STX01, STX15, STX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
