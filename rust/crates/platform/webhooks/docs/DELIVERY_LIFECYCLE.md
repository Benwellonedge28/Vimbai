# Delivery Lifecycle

**Component:** webhooks. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L2123), pinned Git blob 704efa38de68a7ebafe1236e2f18beb7497926dc. [Reconciled master](../WEBHOOKS-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Distinguish queued, attempted, unknown, acknowledged and terminal blocked under owner evidence.

## Authority and qualified outcomes

Webhooks owns qualified subscription/dispatch attempts; Events and business domains own facts and effects. Use synthetic destinations only, no live sends. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Webhooks W1: one committed synthetic event, an admitted synthetic endpoint, one logical delivery and independent receiving evidence. Timeout not classified as no-effect without qualified owner reason. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Layered delivery receipts

### Ownership

Webhooks owns the exact attempt and transport outcome for a registered logical delivery.

### Does not own

It does not own the receiving application’s durable processing, the business event, or the receiver’s downstream effect.

### Invariants

Preserve the legacy transport-derived delivered field where exposed. The qualified route uses distinct TransportResponded and ReceiverApplied kinds; either is linked to the same logical delivery, event edition and authorized destination. HTTP success is not processing, and an owner acknowledgement for a different edition or Book is not applicable. After revocation keep known history but suppress new sends; do not change destination to recover an uncertain outcome.

### Integration

~~~text
Authorized registered endpoint and immutable event
   ↓
Webhooks delivery attempt and evidence classifier
   ↓
Delivery projection and receiver owner
~~~

### Scalability

Bound attempts and candidate receipt lookups per destination; never hide unfinished attempts behind a batch success.

### Determinism

Distinguish attempts by attempt ID and a stable original delivery ID; retain exact occurrence and event revision.

### Resource safety

Use safe Rust, approved transport/security owners, scoped synthetic fixtures only and minimal receipt metadata.

### Errors

MismatchedReceiverEvidence, TransportOutcomeUnknown and DestinationRevoked do not qualify receiver completion.

### Serialization

Carry logical delivery ID, attempt ID, exact event revision, destination revision, transport status and independent receiver evidence status.

### Testing

**Proposed; NotRun.** HTTP success plus no receiver receipt remains transport-only. A well-formed receipt from a different event edition changes no state. Repeating a matched exact receipt cannot add an application.
