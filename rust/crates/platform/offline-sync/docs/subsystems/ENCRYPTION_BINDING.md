# Encryption Binding

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3131), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Protection metadata authenticates tenant, artifact type, scope and key domain

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Moving ciphertext between books fails authentication before decode. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/offline-sync/docs/subsystems/ENCRYPTION_BINDING.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/docs/subsystems/ENCRYPTION_BINDING.md#L8).

Observed source: The pinned owner narrative states the quoted contract boundary. Existing bytes remain unchanged; archived requirements and proposed cases are design-only, not runtime proof.

Required boundary: Opaque protection-reference and externally supplied integrity qualification remain separate from scope authority or owner effect. No key material or cryptographic operations owned here.

**File-specific proposed acceptance (NotRun):** An inert envelope metadata record names source scope A and requested target B, current qualification missing. Withhold without content or crypto action. OF05/OF07 NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns versioned encrypted envelope metadata.

## Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

## Invariants

Revision 49 source observation at 2187ba166dcc (blob 95dd00ce05f6748604a075d084fbb53783565b35): Encryption binding is separately documented from transport.
Proposed protected behavior: Use authenticated scoped context and key version for ciphertext; do not infer plaintext policy permission from envelope integrity.

## Integration

```text
authorized scoped operation and replica evidence
   ↓
versioned encrypted envelope metadata
   ↓
authorized Book and financial effect consumers
```

## Scalability

No semantic limit is imposed on eligible queued operations, streams or replica revisions. Apply explicit bounded work budgets.

## Determinism

Freeze policy, source cut and exact ordering.

## Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

## Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

## Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

## Testing

Proposed acceptance IDs OF05, OF07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
