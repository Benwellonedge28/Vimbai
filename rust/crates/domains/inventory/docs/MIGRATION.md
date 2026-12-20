# MIGRATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3863) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Map immutable item/movement/custody/valuation identities at pinned source cut; validate and fence before publication.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Missing historic batch links force stop and old registry remains sole authority.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Migration proves warehouse-to-lot identity links

### Ownership

This file owns shadow cutover mapping and scoped lineage.

### Does not own

This file does not own changing live stock before qualification.

### Invariants

Compare source to target warehouse, lot and movement links under one verified cut. Equal counts cannot qualify crossed lot mapping. Source remains active until exact coverage and predecessor verification permit activation.

### Integration

~~~text
Authorized old/new cut and identity map
   ↓
Migration proves warehouse-to-lot identity links
   ↓
Inventory cutover gate
~~~

### Scalability

Stream stable directed relationships, not just totals.

### Determinism

Pin cut, map edition and stable IDs.

### Resource safety

Do not disclose other warehouse data on denied scope.

### Errors

LotBindingMismatch, EdgeCoverageIncomplete, CutoverRevisionConflict.

### Serialization

Source/target warehouse and lot IDs, movement, proof and cutoff.

### Testing

**Proposed; NotRun.** Two warehouses have equal totals and crossed lots: fail activation and keep original read route.
