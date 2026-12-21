# COST LAYER INTEGRITY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3808) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Reconcile layer basis, remaining exact quantity, allocation and retained residual before state change.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Unexplained residual of one minor unit blocks layer equivalence, even if quantities match.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Accepted returns restore original layer cost

### Ownership

This file owns scoped historical lot/issue basis on return.

### Does not own

This file does not own warehouse acceptance or processing refunds or posting.

### Invariants

Reinstate only historically traced qualified return units. Use original exact allocation, not current replacement price. When physical return qualifies but original layer does not, retain physical fact and unresolved valuation separately.

### Integration

~~~text
Qualified return and original issue evidence
   ↓
Accepted returns restore original layer cost
   ↓
Costing and Accounting intake
~~~

### Scalability

Stream lot slices with explicit uncovered basis.

### Determinism

Pin original lot, issue and currency across replay.

### Resource safety

Use Common exact Money and bounded eligible units.

### Errors

OriginalLayerUnverified, ReturnExceedsLayer, CurrencyMismatch.

### Serialization

Return and issue IDs, lot revision, exact units and prior cost.

### Testing

**Proposed; NotRun.** Return 2 historically issued at USD3 while current cost USD4: restore USD6 basis once and no inferred posting.
