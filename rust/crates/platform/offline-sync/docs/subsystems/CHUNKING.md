# Chunking

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3120), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Manifest authenticates ordinal, range and expected bytes; same ordinal/different digest is a fault

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Duplicate exact chunk is harmless, conflicting duplicate blocks installation. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns bounded payload framing.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/platform/offline-sync/src/sync.rs:814` (`pub fn pull_entries(`): The synchronization module declares an entry pull operation separately from metadata lookup.

Revision 49 source observation at 2187ba166dcc (blob 4d32d979e2decfa95144104a2a2ccfc2a6128596): Chunking is separated from compression and transport.
Proposed protected behavior: Each frame binds offset and digest; acknowledge only durable contiguous verified prefix and require intact terminal manifest.

Reconciliation rule: A record listing must retain exact requested coverage and observed chunk identity, identifying incomplete result rather than assuming all possible records fit a single response.

# Integration

```text
authorized scoped operation and replica evidence
   ↓
bounded payload framing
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

File-specific proposed acceptance (NotRun): Given mock entry coverage of four IDs split into two logical chunks with only first observed, show first chunk identities and second coverage unavailable.

Proposed acceptance IDs OF02, OF09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]