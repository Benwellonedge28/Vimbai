# Concurrency

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3129), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Per-origin settlement gate serializes compare, apply and terminal receipt while disjoint origins may stage

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Two workers racing identical origin can publish only one disposition. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns native worker admission and per-scope ordering.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/platform/offline-sync/src/conflict.rs:109` (`pub struct Conflict {`): The conflict module declares a separate conflict type for differing observed records.

Revision 49 source observation at 2187ba166dcc (blob abf9a4e173b42b0d9dbf1b83c7d0bc7cf629bd24): Concurrency is specified separately from device protocol.
Proposed protected behavior: Allow independent Books to progress; enforce one current writer fence per protected stream and compare in owner transaction.

Reconciliation rule: Concurrent replica observations preserve both original record editions and comparison cut; same timestamp cannot select a winner without independent resolution result.

# Integration

```text
authorized scoped operation and replica evidence
   ↓
native worker admission and per-scope ordering
   ↓
authorized Book and financial effect consumers
```

# Scalability

No semantic limit is imposed on eligible queued operations, streams or replica revisions. Apply explicit bounded work budgets.

# Determinism

Freeze policy, source cut and exact ordering.

# Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

# Testing

File-specific proposed acceptance (NotRun): Mock replicas with same observation time but different editions R1/R2; comparison displays both and unresolved result, no inferred accepted record.

Proposed acceptance IDs OF05, OF09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]