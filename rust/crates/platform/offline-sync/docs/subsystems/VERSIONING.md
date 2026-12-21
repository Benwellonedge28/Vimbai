# Versioning

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3105), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Version registry identifies exact decoder and required semantics, with explicit transcode qualification

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Unknown required extension is not silently ignored. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns schema and protocol versions.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Revision 49 source observation at 2187ba166dcc (blob 032506fe08b46f07a41d0dc18e3bb72d23e31257): Versioning has a dedicated contract distinct from legacy payload.
Proposed protected behavior: Unknown required capability rejects before effects. Persist encoding and policy versions with offline operation.

Observed pinned source `rust/crates/platform/offline-sync/src/conflict.rs:72` (`let version = number(declared, "version") as i64;`): The pinned claim parser casts a numeric version field to an integer after validating key presence.

Reconciliation rule: Preserve supplied version representation and explicit validity independently; fractional or missing version must not become a valid integer revision silently.

# Integration

```text
authorized scoped operation and replica evidence
   ↓
schema and protocol versions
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

File-specific proposed acceptance (NotRun): Synthetic administrative claims version 2, 2.5 and missing version classify as valid revision 2, invalid fractional and absent respectively.

Proposed acceptance IDs OF01, OF06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
