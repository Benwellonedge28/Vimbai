# STOCK MOVEMENT INTEGRITY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3807) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Check movement identity, conservation across source/destination effects and protected append history.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Interrupted commit exposes neither half of new movement; old position remains readable.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Count correction applies frozen discrepancy only

### Ownership

This file owns authorized count delta and intervening movement lineage.

### Does not own

This file does not own authorizing counts or posting financial entries.

### Invariants

Compute delta from expected and counted at same cut. Preserve qualified movements after cut and apply only the delta to current quantity. An identity or scope mismatch reopens review; never write observed count as latest absolute stock.

### Integration

~~~text
Qualified count evidence and later movements
   ↓
Count correction applies frozen discrepancy only
   ↓
Stock movement history
~~~

### Scalability

Page fixed lot/bin frontier and flag gaps.

### Determinism

Pin exact unit, cutoff and original correction.

### Resource safety

Don't overwrite independently accepted movements.

### Errors

CutoffMismatch, LaterHistoryUnresolved, ReplayConflict.

### Serialization

Count/lot IDs, expected/observed amount, latest frontier and delta.

### Testing

**Proposed; NotRun.** Expected 10, counted 8, +3 arrives: 13 before approval, 11 after applying −2, not 8.
