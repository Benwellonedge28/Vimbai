# Destination Security

**Component:** webhooks. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L2116), pinned Git blob 704efa38de68a7ebafe1236e2f18beb7497926dc. [Reconciled master](../WEBHOOKS-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Qualified egress and destination evidence revalidated at authorized dispatch.

## Authority and qualified outcomes

Webhooks owns qualified subscription/dispatch attempts; Events and business domains own facts and effects. Use synthetic destinations only, no live sends. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Webhooks W1: one committed synthetic event, an admitted synthetic endpoint, one logical delivery and independent receiving evidence. Disallowed synthetic destination emits no requests. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/webhooks/docs/DESTINATION_SECURITY.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/docs/DESTINATION_SECURITY.md#L8).

Observed source: Pinned narrative separates destination evidence qualification from independent delivery outcomes and uses synthetic destinations.

Required boundary: Preserve opaque destination descriptor edition, supplied review reference and original intended-delivery record independently; historical destination status cannot qualify modified edition, establish recipient receipt or permit an outbound request from a catalogue read.

**File-specific proposed acceptance (NotRun):** Two synthetic destination metadata descriptors share nickname but different original endpoint editions; one has supplied review pointer for earlier edition. Reader reports distinct coverage without addresses, network or dispatch.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns current destination qualification.

## Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

## Invariants

Revision 65 source observation at 2187ba166dcc (blob a7d2953f6a6f011f67e2d22693569bc34d8be836): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Protect scope, allowed endpoint and exact payload at connection boundary, no automatic policy relaxation on retry/redirection.

## Integration

```text
authorized scoped connector or event evidence
   ↓
current destination qualification
   ↓
qualified consumer or delivery boundary
```

## Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

## Determinism

Pin stable identity, effective policy, payload type, version and ordering.

## Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

## Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

## Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

## Testing

Proposed acceptance IDs ECX05, ECX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
