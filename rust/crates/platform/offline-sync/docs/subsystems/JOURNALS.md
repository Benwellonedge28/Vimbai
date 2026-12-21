# Journals

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3095), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Local durable journal preserves original envelope and withheld settlement across restart

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Crash after upload before receipt preserves pending entry. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md) line 3095. The pinned master lists journals separately from replication and push; existing text preserves original envelope and pending settlement across restart.

Required invariant: Journal coverage retains original observation IDs, revision and pending outcomes even when a new local view is derived.

Proposed acceptance (NotRun): Synthetic journal stores two original draft observations; restored snapshot covers one. Report partial coverage without dropping the missing original.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns replica journal staging and owner receipts.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 49 source observation at 2187ba166dcc (blob 0a54ed252a290b7cb47de8c3f9c2afa098312b6c): Journal design is separate from opaque transport.
Proposed protected behavior: Only owner evidence promotes financial draft; recover Unknown by original key and exact bytes.

#### Integration

```text
authorized scoped operation and replica evidence
   ↓
replica journal staging and owner receipts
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

Proposed acceptance IDs OF04, OF08, OF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
