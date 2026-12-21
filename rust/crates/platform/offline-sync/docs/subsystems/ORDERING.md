# Ordering

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3103), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Inter-origin scheduling cannot reorder committed effects inside an atomic group

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Receive member 2 before member 1; stage only, publish neither. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns stable order and prior dependencies.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Revision 49 source observation at 2187ba166dcc (blob c7c7ec9316eeb3a98d3edb1835d1113f3af9919d): Ordering is documented separately from sequencing.
Proposed protected behavior: Pin order by scoped causal predecessor and authority decisions, not untrusted timestamp; preserve concurrent operations for policy resolution.

Observed pinned source `rust/crates/platform/offline-sync/src/sync.rs:830` (`rows.sort_by_key(`): The legacy pull view sorts entries by integer sequence before truncating to the requested limit.

Reconciliation rule: Report returned sequence interval independently from the declared high-water revision; a shorter page does not claim full coverage.

# Integration

```text
authorized scoped operation and replica evidence
   ↓
stable order and prior dependencies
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

File-specific proposed acceptance (NotRun): Rows 1,2,3 and page limit 2 return first interval 1–2 and high-water 3 separately; unresolved continuation remains explicit.

Proposed acceptance IDs OF03, OF08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
