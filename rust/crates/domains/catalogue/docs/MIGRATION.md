# Migration

**Component:** catalogue. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3118), pinned Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Reconciled master](../CATALOGUE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Map stable historical scope and revisions, then independently validate shadow before handoff.

## Authority and qualified outcomes

Catalogue owns commercial/product/service/offer revisions and publication, not stock, money movement, journal entries or policy issuance. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Catalogue A1: an approved new price revision for one Book and a distinct authorized historical read at old cut. Missing original price link leaves source selected, not retired. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Scoped Catalogue cutover reconciles exact vendor and offering links

### Ownership

This file owns old-to-new Catalogue identity mapping and shadow activation verification.

### Does not own

This file does not own replacing procurement supplier authority, altering grants or retiring current data before successful cutover.

### Invariants

Compare every qualified import association by original scoped product and vendor identities and original revision; equal counts or display names are insufficient. A shadow target stays provisional until all links resolve. Interruption after durable staged receipt is resolved by original operation before any restage or pointer change.

### Integration

~~~text
Approved import mapping and source/target scoped editions
   ↓
Scoped Catalogue cutover reconciles exact vendor and offering links
   ↓
Catalogue cutover owner and historical readers
~~~

### Scalability

Stream mappings and edges by pinned source and target cut with explicit unexplored ranges.

### Determinism

Pin identity map, supplier associations, predecessor revision and operation so replay cannot alter mappings or restage accepted rows.

### Resource safety

Do not activate if lineage is unresolved; retain active predecessor and protect supplier metadata.

### Errors

AssociationMismatch, ShadowCutIncomplete, StagedOutcomeUnknown.

### Serialization

Scoped old/new product and vendor IDs and revision, operation/staging receipts and disposition.

### Testing

**Proposed; NotRun.** Swap vendor links on two candidate entries with identical counts, so activation fails. Restore verified original mapping; lost staged reply does not add duplicates.
