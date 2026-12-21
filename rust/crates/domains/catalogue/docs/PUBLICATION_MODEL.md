# Publication Model

**Component:** catalogue. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/catalogue/CATALOGUE-DESIGN.md#L3082), pinned Git blob b7324fed1e8094b194d8bd37c134f6090620e28b. [Reconciled master](../CATALOGUE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Stage validated manifest and bind audience, approval and expected active pointer.

## Authority and qualified outcomes

Catalogue owns commercial/product/service/offer revisions and publication, not stock, money movement, journal entries or policy issuance. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Catalogue A1: an approved new price revision for one Book and a distinct authorized historical read at old cut. Interruption before commit leaves predecessor selected. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Catalogue publication and delivery evidence remain distinct

### Ownership

This file owns edition publication identity, approved audiences and per-edition event evidence.

### Does not own

This file does not own stock or sales effects, authorizing downstream disclosure, or delivering a bill.

### Invariants

Bind immutable edition and expected active pointer to approval. A committed publication event may be repeated but remains one edition event. A queued event does not confer audience permission: delivery audiences need current qualification, and refusal leaves prior published lineage intact.

### Integration

~~~text
Validated scoped manifest and authorized publication decision
   ↓
Catalogue publication and delivery evidence remain distinct
   ↓
Catalogue edition readers and Events delivery
~~~

### Scalability

Batch manifest verification with explicit completeness; event delivery can progress independently per recipient.

### Determinism

Bind edition, audience decision version and event identity; retries reuse original committed edition/event rather than recompute it.

### Resource safety

Recheck authorization at emission and delivery boundary; do not expose protected names after revocation.

### Errors

PublicationPointerChanged, AudienceRevoked, OriginalEventOutcomeUnknown.

### Serialization

Edition and predecessor, manifest version, original event ID, scoped audiences and separate delivery states.

### Testing

**Proposed; NotRun.** Deliver an edition event twice and revoke a subscriber after queueing: one event lineage, no protected disclosure or stock/financial effect.
