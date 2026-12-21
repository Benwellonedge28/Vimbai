# Endpoint Verification

**Component:** webhooks. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L2117), pinned Git blob 704efa38de68a7ebafe1236e2f18beb7497926dc. [Reconciled master](../WEBHOOKS-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Validate exact destination revision with bounded purpose-qualified proof.

## Authority and qualified outcomes

Webhooks owns qualified subscription/dispatch attempts; Events and business domains own facts and effects. Use synthetic destinations only, no live sends. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Webhooks W1: one committed synthetic event, an admitted synthetic endpoint, one logical delivery and independent receiving evidence. Earlier proof never applies to changed destination or broader event access. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/webhooks/docs/ENDPOINT_VERIFICATION.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/docs/ENDPOINT_VERIFICATION.md#L8).

Observed source: Pinned owner narrative binds endpoint verification evidence to exact destination revision and separate receiving evidence.

Required boundary: Record only opaque supplied endpoint review/result descriptors and original destination/profile edition with explicit coverage; historic evidence never proves approval or delivery at a changed endpoint. Import/reader does not challenge, validate, connect or send.

**File-specific proposed acceptance (NotRun):** Two fictitious endpoint reviews share valid label but cite different source edition IDs; one lacks matching supplied result pointer. Reader keeps recorded metadata distinctions and no endpoint operation.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns independent destination grant and identity.

## Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

## Invariants

Revision 65 source observation at 2187ba166dcc (blob 946d7498066e474f65fd547a26306c07c16054c1): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Latest approved revision required at dispatch; changing an address doesn't inherit old activation or proof.

## Integration

```text
authorized scoped connector or event evidence
   ↓
independent destination grant and identity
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

Proposed acceptance IDs ECX05, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
