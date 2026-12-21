# Push

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3097), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Destination resolves possibly dispatched identity before retrying effects

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Lost successful acknowledgment never triggers second posting. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) line 3097. The pinned master locates push among replication subsystems; existing design differentiates destination resolution and authoritative effects.

Required invariant: The push descriptor records operation ID, accepted observation count and missing receipt count separately; a partial acknowledgment cannot qualify all records.

Proposed acceptance (NotRun): A synthetic batch of five contains two observed acknowledgments and three missing; report two acknowledged and three unresolved.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns push intake and durable acknowledgement.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 49 source observation at 2187ba166dcc (blob 73d82fb2d72ad1e1d27de099ae675942a8ed05ea): Push design coexists with legacy duplicate-skipping behavior.
Proposed protected behavior: Exact repeat returns prior receipt, changed bytes conflict, and contained actor cannot advance stored head.

#### Integration

```text
authorized scoped operation and replica evidence
   ↓
push intake and durable acknowledgement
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

Proposed acceptance IDs OF02, OF05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
