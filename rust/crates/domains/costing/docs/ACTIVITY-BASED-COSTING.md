# Activity Based Costing

**Component:** costing. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/COSTING-DESIGN.md#L3907), pinned Git blob 5cce306c77eb02b1f9d129eeb00eb083f78c0b9d. [Reconciled master](../COSTING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Bind activities, approved drivers and receiver consumption to pool-specific allocation; resource pools and activities remain distinct.

## Authority and qualified outcomes

Costing owns cost interpretation and method/trace selection. Use qualified Common and Calculations interfaces; no stock movement, policy decisions or financial posting. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Costing C1: synthetic USD 100 source pool, frozen input set and separately qualified eligible cost objects. A 100 pool split 3:2 yields 60:40; an undeclared activity cannot inherit another pool rate. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.
