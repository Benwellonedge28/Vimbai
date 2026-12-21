# Bundle Model

**Component:** catalogue. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3074), pinned Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Reconciled master](../CATALOGUE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Version exact component quantities/edges and validate graph and scope.

## Authority and qualified outcomes

Catalogue owns commercial/product/service/offer revisions and publication, not stock, money movement, journal entries or policy issuance. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Catalogue A1: an approved new price revision for one Book and a distinct authorized historical read at old cut. Cycle blocks publication, with no Inventory or journal effect. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Publish finite bundle graphs by pinned component revision

### Ownership

This file owns structural validity of scoped commercial bundle and replacement edges.

### Does not own

This file does not own creating stock reservations, recalculating accepted sale terms or changing Inventory quantities.

### Invariants

Preserve versioned exact graph and scope. Pin each component revision, quantity and unit and qualify each optional replacement separately. A currently available alternative cannot silently replace the accepted original component; reject any cycle at publication without changing active predecessor.

### Integration

~~~text
Scoped component graph and approved substitution rules
   ↓
Publish finite bundle graphs by pinned component revision
   ↓
Catalogue publication and order proposals
~~~

### Scalability

Traverse graph with resource bounds and stable identities; exhausted validation leaves the bundle unqualified, not valid.

### Determinism

Reorder graph input without changing canonical edges or cycle outcome; replacement keeps the exact originating component reference.

### Resource safety

Validate authorization and graph completeness without executing Inventory or Ledger effects.

### Errors

BundleCycle, ComponentRevisionUnknown, SubstitutionUnapproved.

### Serialization

Bundle/revision, component revision keys and exact units, edge roles and validation disposition.

### Testing

**Proposed; NotRun.** A bundle has two units of A and approved alternative B. Bind exact IDs without silently choosing B. Add edge B-to-bundle and reject cycle without activating it.
