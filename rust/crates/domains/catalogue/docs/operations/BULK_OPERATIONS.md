# Bulk Operations

**Workstream:** Operational handoff. **Status:** Proposed / NotRun.  
**Requirement:** [Pinned named document](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3319), Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Companion master](../../CATALOGUE-DESIGN.md).

## Authority, inputs and processing

Pin ordered manifest, scoped stable IDs and atomicity rule before preparation.

## Outcome and acceptance evidence

All-or-none mode leaves zero updates on one conflict; equivalent retry preserves original outcome.

For a read, retain exact as-of scope and known coverage; partial or unknown is not empty. For a mutation, bind expected revision, stable scoped intent and canonical digest. Equivalent confirmed retry resolves the original; changed intent conflicts and ambiguous reply remains unknown until independently resolved.

## Dependencies and exclusions

Catalogue owns scoped commercial definitions, offers and publication evidence, not access decisions, underlying stock, statutory determination, payments or financial posting. Reuse Common exact types and qualified pure calculation and storage providers. If a mandatory dependency is unavailable, block activation without silently weakening the contract. Use Safe Rust only for future implementation; no test or repository change is established by preparing this document.
