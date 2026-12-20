# Identifier Model

**Component:** catalogue. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3066), pinned Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Reconciled master](../CATALOGUE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Interpret stable alternate IDs by namespace, issuer and scope, not label.

## Authority and qualified outcomes

Catalogue owns commercial/product/service/offer revisions and publication, not stock, money movement, journal entries or policy issuance. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Catalogue A1: an approved new price revision for one Book and a distinct authorized historical read at old cut. A reused barcode from different namespace cannot overwrite earlier binding. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Scoped aliases retain historical offer identity

### Ownership

This file owns stable offering IDs, scoped alias association and historical lookup.

### Does not own

This file does not own issuing supplier identities or rewriting consumer documents.

### Invariants

Keep alternate IDs bound by namespace, issuer and scope. A rename creates a new display or alias revision, not a new offering. Existing quotes retain their original stable offering ID; same or renamed text in another Catalogue cannot bind an older quote.

### Integration

~~~text
Scoped offering identity and approved alias revision
   ↓
Scoped aliases retain historical offer identity
   ↓
Historical quote and Catalogue readers
~~~

### Scalability

Index aliases by scope and validity cut with explicit ambiguous results across candidate pages.

### Determinism

Bind original offer ID, alias revision and issuer; locale/display order cannot override candidate identity.

### Resource safety

Keep ambiguous lookups unresolved and never disclose other Catalogue identities to a scoped reader.

### Errors

AliasAmbiguous, NamespaceMismatch, HistoricalBindingUnverified.

### Serialization

Stable offering ID, alias issuer and namespace, revision interval and original reference.

### Testing

**Proposed; NotRun.** Rename Item A after quote creation; original quote still locates its A ID. Same label in another Catalogue cannot substitute for it.
