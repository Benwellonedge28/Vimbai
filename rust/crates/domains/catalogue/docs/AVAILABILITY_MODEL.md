# Availability Model

**Component:** catalogue. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3075), pinned Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Reconciled master](../CATALOGUE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Read exact external stock/service evidence separately from commercial visibility.

## Authority and qualified outcomes

Catalogue owns commercial/product/service/offer revisions and publication, not stock, money movement, journal entries or policy issuance. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Catalogue A1: an approved new price revision for one Book and a distinct authorized historical read at old cut. A visible offer lacking owned availability remains unknown, not available or zero. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Availability projection qualifies owner, freshness and sellable unit

### Ownership

This file owns presentation of qualified external availability distinct from listing visibility.

### Does not own

This file does not own owning or reserving stock, selecting stock movements or treating catalogue status as evidence of supply.

### Invariants

Keep visible active listing separately from available. To present sellable quantity, Inventory evidence must identify exact site, scoped item/variant, unit, cutoff and status. A stale cached observation may remain labelled stale when disclosure is allowed; unsupported or inaccessible availability is unknown, not zero or available.

### Integration

~~~text
Visible offering and independently qualified Inventory snapshot
   ↓
Availability projection qualifies owner, freshness and sellable unit
   ↓
Commercial product views and Sales availability enquiry
~~~

### Scalability

Resolve in bounded pages with independently checked coverage and freshness per item/site, never treating a missing page as zero stock.

### Determinism

Use pinned cutoff and exact unit/reference, not ingestion time or labels; distinguish unobserved from verified zero.

### Resource safety

Recheck read access on continuation and never create a reservation merely by reading availability.

### Errors

AvailabilityUnknown, SnapshotStale, InventoryScopeMismatch.

### Serialization

Offering and variant revision, site/unit and cutoff, availability state, optional qualified exact quantity.

### Testing

**Proposed; NotRun.** An active listing has cached quantity 10 but no current qualified Inventory snapshot: show unknown or labelled stale, never promise 10 sellable.
