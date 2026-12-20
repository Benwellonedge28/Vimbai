# Price Resolution

**Component:** catalogue. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3070), pinned Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Reconciled master](../CATALOGUE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Evaluate eligible offers at exact cut under explicit precedence and approved comparison.

## Authority and qualified outcomes

Catalogue owns commercial/product/service/offer revisions and publication, not stock, money movement, journal entries or policy issuance. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Catalogue A1: an approved new price revision for one Book and a distinct authorized historical read at old cut. Equal-priority overlapping offers remain ambiguous, not insertion-order winner. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Accepted quote retains its price resolution evidence

### Ownership

This file owns exact scoped commercial price selection and immutable accepted quote provenance.

### Does not own

This file does not own executing customer payments or recalculating an already accepted offer.

### Invariants

Resolve eligible offers at the approved cut with explicit precedence. Store the winning price list and rule revisions, exact currency and amount on accepted quote evidence. A superseding list affects only new resolutions. Re-quote requires a separate approved transition; equal-priority overlapping results remain unresolved.

### Integration

~~~text
Offering revision, scoped price inputs and quote acceptance event
   ↓
Accepted quote retains its price resolution evidence
   ↓
Sales quote and Invoicing readers
~~~

### Scalability

Page eligible offers at a consistent cut and qualify coverage before resolving apparent single winners.

### Determinism

Fix exact Money, list/rule revisions, validity cut and applied precedence; no ingestion-order fallback.

### Resource safety

Retain approved original price and check current read scope; no implicit invoice rewrite.

### Errors

ConflictingPriceRules, ResolutionCoverageUnknown, RequoteApprovalRequired.

### Serialization

Quote and offer versions, approved time cut and policy, exact unit price, currency and selection trace.

### Testing

**Proposed; NotRun.** Accept USD10 under R1; activate USD12 under R2. Historical accepted quote stays USD10, while a separately approved new quote may resolve at USD12.
