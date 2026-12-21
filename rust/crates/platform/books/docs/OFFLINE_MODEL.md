# Offline model

**Contract:** TRUST3-BK-13 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1920](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1920). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Admit local operation only under scoped configured evidence. Distinguish local persisted draft, pending authoritative effect and remotely acknowledged state; retain retry identity.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

OfflineEvidenceInsufficient for authority-sensitive effects without required current proof.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-13-A1)

Offline device opens an authorized local Book but cannot claim remote sync or a committed ownership change.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [BOOKS-DESIGN.md](../BOOKS-DESIGN.md) line 1920. The pinned Books master lists the offline-model narrative separately from portability; the existing design distinguishes local drafts from authoritative effects.

Required invariant: A cached view, locally persisted draft and authoritative owner receipt remain separate kinds even when they name one Book edition. No state promotion based only on label.

Proposed acceptance (NotRun): Synthetic Book revision R has a local draft and stale cached view, no owner receipt; retain both and report authoritative state unknown.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns offline permission and read model.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 49 source observation at 2187ba166dcc (blob 339d6c028d2d0cffb6295c23d72ef025cd9ba9a4): Offline behavior is modeled separately from portability.
Proposed protected behavior: Separate read-only cached view, allowed local draft and explicitly permitted protected execution. No fallback to remote-only overwrite.

#### Integration

```text
authorized scoped operation and replica evidence
   ↓
offline permission and read model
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

Proposed acceptance IDs OF01, OF05, OF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
