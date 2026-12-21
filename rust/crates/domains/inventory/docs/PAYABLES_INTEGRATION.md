# PAYABLES INTEGRATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3826) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Supply qualified purchase receipt reference and variance witness; AP owns supplier obligation.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Partial receipt 4/5 cannot be represented as full receipt in three-way evidence.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Receipt-line eligibility and held quantities

### Ownership

Inventory owns custody/acceptance facts and the typed variance witness forwarded to AP.

### Does not own

It does not own supplier obligations, invoice matches, entitlement to pay or settlement. The standalone Inventory implementation is still proposed.

### Invariants

Carry ordered, custody-received, accepted and held quantities separately with stable order-line and receipt-line links. Never present the same receipt evidence as new when a held unit is later accepted. That approval contributes only its positive accepted delta, with original receipt identity and a new evidence revision. Commercial ownership and qualified unit equivalence must be independently available; a receipt with unknown units or consigned ownership does not qualify an owned-stock amount.

### Integration

~~~text
Scoped order line + verified receipt and inspection
   ↓
Inventory accepted-delta/variance witness
   ↓
Payables distinct matching proposal
~~~

### Scalability

Keep cumulative qualified linked quantities by line and effective cutoff with bounded ordered pages; report unresolved coverage explicitly.

### Determinism

Anchor receipt revision, lot if relevant, original unit and qualified unit conversion, and the authorised owner scope.

### Resource safety

Use safe Rust and bounded exact quantities. A data correction must preserve original receipt evidence and not change confirmed payable history.

### Errors

HeldPending, UnitBasisUnknown and ReceiptOwnerMismatch cannot increase confirmed eligibility.

### Serialization

Carry order line ID, receipt line ID, prior/current accepted amount and approved exact delta, unit, owner scope and evidence revision.

### Testing

**Proposed; NotRun.** Of ten ordered, eight received, seven accepted and one held: only seven qualify. When the held unit is separately approved later, add exactly one, not eight more; repeat of that revision adds zero.
