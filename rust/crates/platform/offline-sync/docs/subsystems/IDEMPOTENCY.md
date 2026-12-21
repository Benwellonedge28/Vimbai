# Idempotency

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3114), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Resolve same scope, identity and digest against durable original outcome; altered digest refuses

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Replay identical operation under new connection applies it once. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) line 3114. The pinned offline-sync master includes a separate subsystem idempotency narrative; existing text distinguishes exact identity and digest from durable outcome.

Required invariant: An identical synthetic operation record retains original identity, and a missing owner receipt remains missing; changed content edition is separate conflict evidence.

Proposed acceptance (NotRun): Operation X occurs twice with the same content edition but no owner receipt; deduplicate observation, owner status unknown. A conflicting edition is recorded separately.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns stable original operation identities.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 49 source observation at 2187ba166dcc (blob e158eda7802a60147850b7c5020467abfab7b53a): Dedicated idempotency document exists beside compatibility duplicate-skip.
Proposed protected behavior: Scope operation ID to authority and effect; expired transport/cache records cannot enable financial reexecution.

#### Integration

```text
authorized scoped operation and replica evidence
   ↓
stable original operation identities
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
