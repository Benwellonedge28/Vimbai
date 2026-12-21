# Conflict Detection

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3106), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Compare original base and current typed authoritative versions at decision

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Value changes and returns to original content at new version; stale expected version still conflicts. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns typed conflict classification.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Revision 49 source observation at 2187ba166dcc (blob 24260dd0c19de1e6b3619c252b845574954a3a17): Conflict detection is separate from resolution.
Proposed protected behavior: Version mismatch, duplicate, same-ID different bytes and payload loss must be different outcomes and visible only to authorized viewer.

Observed pinned source `rust/crates/platform/offline-sync/src/conflict.rs:187` (`claimed: claim.version,`): The conflict result retains the claimed version and the currently held version as separate fields.

Reconciliation rule: A conflict notice carries the exact record ID and both observed revision numbers, not a synthesized applied revision.

# Integration

```text
authorized scoped operation and replica evidence
   ↓
typed conflict classification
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

File-specific proposed acceptance (NotRun): Office note claims revision 3 while held revision 5. Present claimed 3 and current 5 as unresolved and do not promote either to revision 6.

Proposed acceptance IDs OF02, OF03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
