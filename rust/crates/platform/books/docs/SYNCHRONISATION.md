# Synchronisation

**Contract:** TRUST3-BK-14 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1921](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1921). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Pass scoped encrypted changes to Offline Sync and consume verified sequence/checkpoint receipts. Route financial conflicts to original effect authority.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

SyncCheckpointMismatch does not advance acknowledged state.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-14-A1)

Receive a sequence gap; last verified checkpoint remains observable and success receipt is absent.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [BOOKS-DESIGN.md](../BOOKS-DESIGN.md) line 1921. The pinned Books master lists synchronisation separately from offline-model and concurrency narratives; existing narrative assigns sync coordination to Offline Sync.

Required invariant: The sync descriptor binds original Book revision, checkpoint coverage and independently observed owner outcome without treating transport receipt as posted state.

Proposed acceptance (NotRun): A synthetic sync page reports two staged records and continuation, no owner result; retain partially staged status and original revision.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns Book-level sync handoff.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 49 source observation at 2187ba166dcc (blob 644a1653f8ee48e661e4c0f5a40396466acf1da3): Sync is a distinct Books integration design.
Proposed protected behavior: No replay as writer after restore; bind authorized operation and key while respecting owned history.

#### Integration

```text
authorized scoped operation and replica evidence
   ↓
Book-level sync handoff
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

Proposed acceptance IDs OF05, OF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
