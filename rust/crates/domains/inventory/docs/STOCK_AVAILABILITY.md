# STOCK AVAILABILITY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3810) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Publish qualified availability with explicit freshness and coverage for each location/class, not unscoped total.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Complete A=3 and unknown B cannot imply regional 3, but A remains independently answerable.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Owned stock reservations do not consume consigned stock

### Ownership

This file owns availability qualification and disjoint stock classes.

### Does not own

This file does not own deciding title, supplier terms or posting.

### Invariants

Separate owned, consigned, held and reserved classes. A qualified reservation consumes exact owned-lot units at expected revision; shared consignment is not fallback. Unknown reserve result is reconciled before headroom is released.

### Integration

~~~text
Scoped inventory and ownership evidence
   ↓
Owned stock reservations do not consume consigned stock
   ↓
Reservation gate and availability view
~~~

### Scalability

Stable cut per site and lot.

### Determinism

Pin exact class/unit, original operation and revision.

### Resource safety

Protect supplier references and refuse unqualified fallback.

### Errors

OwnedCapacityInsufficient, StockRevisionConflict, EligibilityUnverified.

### Serialization

Book/site/lot IDs, class, exact available units and receipt.

### Testing

**Proposed; NotRun.** 10 owned plus 3 consigned, two requests for 6 owned: at most one succeeds and no consigned stock supplies the shortfall.
