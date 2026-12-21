# QUANTITY INTEGRITY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting engineering documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3805) · Git blob 92bbb37a6c8bec3d6773a02e1975981434822bce. [Reconciled master](../INVENTORY-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Check unit/precision semantics before arithmetic, reserve exact work and expose rounding only if explicitly allowed.

## Existing behavior and boundary

Inventory documents specify a target owner only. The pinned tree has the master but no registered standalone Inventory implementation. Preserve all independently owned legacy entries until migration covers identity/history and physical stock, custody and valuation independently. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Three qualified thirds give one exactly; rational count rejected when profile requires discrete units.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Historical package evidence preserves lot quantities

### Ownership

This file owns qualification of exact package-to-stock conversion.

### Does not own

This file does not own defining Catalogue packs or guessing measurements.

### Invariants

Retain source amount, base unit and effective Catalogue pack revision. Fixed conversion replays prior result after later pack revision changes. Variable pack needs independently measured lot amount; otherwise unresolved, never rounded into acceptance.

### Integration

~~~text
Qualified pack and lot receipt
   ↓
Historical package evidence preserves lot quantities
   ↓
Inventory movement reader
~~~

### Scalability

Page scoped lot quantities and missing conversion coverage.

### Determinism

Pin lot, unit and pack edition.

### Resource safety

Do not mutate stock on unknown evidence.

### Errors

UnsupportedPrecision, MissingPackBasis, UnitMismatch.

### Serialization

Source amount/unit, pack and lot IDs and exact base quantity.

### Testing

**Proposed; NotRun.** 3 cartons ×12 yield 36 under R1; later R2 ×10 cannot rewrite History. Unknown variable carton remains unresolved.
