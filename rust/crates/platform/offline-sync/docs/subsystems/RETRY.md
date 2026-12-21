# Retry

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3127), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Retry classes distinguish backoff, original-identity resolution and permanent refusal

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Network timeout after dispatch routes to resolution rather than fresh submit. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) line 3127. The pinned master lists retry separately from scheduling and backpressure; existing narrative distinguishes unknown and permanent refusal.

Required invariant: Retry observation record carries original identity, classified failure and classification provenance; uncertain and refused outcomes remain distinct.

Proposed acceptance (NotRun): Synthetic record sees timeout after an observed handoff; keep outcome unknown rather than reclassifying as refused or proposing a fresh identity.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns retry and unknown transport handling.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 49 source observation at 2187ba166dcc (blob df1582d4e6ebac0d7163090ae14b324847d8ae95): Retry design separately addresses resumed operations.
Proposed protected behavior: Timeout after possible effect is Unknown; lookup original operation ID and verified owner receipt instead of issuing another transaction.

#### Integration

```text
authorized scoped operation and replica evidence
   ↓
retry and unknown transport handling
   ↓
authorized Book and financial effect consumers
```

#### Scalability

No semantic limit is imposed on eligible queued operations, streams or replica revisions. Apply explicit bounded work budgets.

#### Determinism

Freeze policy, source cut and exact ordering.

#### Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

#### Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

#### Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

#### Testing

Proposed acceptance IDs OF02, OF04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
