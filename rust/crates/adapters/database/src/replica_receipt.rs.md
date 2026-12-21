# replica_receipt.rs design contract

**Contract:** TRUST6-019 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/replica_receipt.rs). Pinned source sampled (2697d66a3330c00bbe31d38e7dbc404c3421443e). Sampled code has scoped receipt, device fence and staged-write shapes.

## Owned behavior

Apply verified receipt to exact pending scoped replica and update confirmed cursor atomically; bind sequence, digest and device proof.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReplicaReceiptUnqualified leaves provisional state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-019-A1

Crash after receipt storage; replay resumes one advancement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep restored historical replica evidence inactive

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2697d66a3330c00bbe31d38e7dbc404c3421443e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Replica receipt adapter and authority ledger

**Typed input and preconditions:** Device fence, current enrollment epoch, signed receipt, original pending ID and digests; pinned rejects restored pending/clock/prior receipt rows in apply path..

**Required result:** Persist new application only after fresh owner qualification, original scope/effect binding and matching replica acknowledgement. Archive remains readable history.

**Failure/no-effect boundary:** No replay through obsolete enrollment or substitute operation; restore does not synthesize applied receipt.

**Acceptance cases (NotRun):**

- B110-07-A: Restored prior receipt same amount and digest does not advance current device clock.
- B110-07-B: Fresh enrolled replica applying eligible signed original receipt reaches Ack exactly once.


## Batch 111 readiness rider: Apply only the receipt for original pending operation

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2697d66a3330c00bbe31d38e7dbc404c3421443e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Replica store and authorized authority receipt issuer

**Typed input and preconditions:** Book/device, PendingId, exact lease/sequence, submission and sealed digests and independent receipt; pinned checks matched prior evidence..

**Required result:** Only matched original receipt advances durable local apply state; identical repeated apply is idempotent.

**Failure/no-effect boundary:** A matching value or success flag with unrelated receipt leaves apply unchanged.

**Acceptance cases (NotRun):**

- B111-13-A: Verified receipt clears the one original pending operation when correct.
- B111-13-B: Valid receipt from a different synthetic operation cannot clear this item.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/adapters/database/src/replica_receipt.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/replica_receipt.rs#L28). AppliedReceipt has a replayed flag in the pinned type; that observation is a compatibility shape, not primary commitment or complete replication proof.

Reconciliation rule: A receipt-summary view preserves original receipt identity, replay indicator and independently supplied originating owner evidence separately. Replayed status does not create an additional commitment or infer missing history.

File-specific proposed acceptance (NotRun): Two synthetic read-side receipt summaries refer to one original owner receipt, one marked replayed. Keep one distinct owner identity and two observation summaries; no replica application, authorization, financial posting or writes.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/replica_receipt.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/replica_receipt.rs). Start at the pinned review anchor **struct ReceiptApplication**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 66 source evidence: Pinned source rust/crates/adapters/database/src/replica_receipt.rs (blob 2697d66a3330c00bbe31d38e7dbc404c3421443e): ReceiptApplication carries authority receipt, journal hashes, sequence, payload digests and device fence; AppliedReceipt distinguishes replay.

Required behavior: Bind preserved authority receipt and scoped device fence at actual commit; receipt application replay must not produce a second posting.

Revision 49 source observation at 2187ba166dcc (blob 2697d66a3330c00bbe31d38e7dbc404c3421443e): Store persists authoritative result beside provisional record.

Proposed protected behavior: Apply once against exact provisional identity; mismatch cannot remove draft or set Posted.

Revision 44 source observation at 2187ba166dcc (blob 2697d66a3330c00bbe31d38e7dbc404c3421443e): Verified receipt is stored beside provisional record.

Proposed protected behavior: Apply same receipt once, reject conflicting digest and protect reader visibility until associated state and receipt agree.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

Applying a replica receipt is local replication evidence tied to a source identity and position. It does not create a second primary posting or prove missing history is complete.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/replica_receipt.rs
   ↓
effect owner or authorized recovery reader
```

## Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

## Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs OF04, OF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.

J09: repeated receipt leaves one replica application; wrong source or missing cut remains unresolved. Proposed fixture; NotRun.

DBX01 (NotRun): Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting. DBX04 (NotRun): Race same operation twice, then reuse its key with changed content. Expected: One effect, one stable receipt, and a typed collision for changed content; independent Books cannot retrieve each other's receipt. DBX14 (NotRun): Worker A expires, worker B claims and resolves the operation; delayed A attempts to advance progress. Expected: Stale fence is rejected; B's outcome remains unchanged and only one owner effect exists.


---




---

## F0636 · rust/crates/adapters/database/src/replica_receipt.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/replica_receipt.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/replica_receipt.rs.md)

Source Git blob: 2697d66a3330c00bbe31d38e7dbc404c3421443e. Companion SHA-256: 8045387ee182a4d7cb1425f97aae7d024eeca1e2cf9ace3cb6b2f180baa953e7.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct ReceiptApplication, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/replica_receipt.rs#L11)
- [struct AppliedReceipt, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/replica_receipt.rs#L26)
- [struct ReceiptWrite, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/replica_receipt.rs#L31)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


#### Revision 66: Recovery evidence

Pinned source rust/crates/adapters/database/src/replica_receipt.rs (blob 2697d66a3330c00bbe31d38e7dbc404c3421443e): ReceiptApplication carries authority receipt, journal hashes, sequence, payload digests and device fence; AppliedReceipt distinguishes replay.

Proposed: Bind preserved authority receipt and scoped device fence at actual commit; receipt application replay must not produce a second posting.

Acceptance: DBX01 (NotRun): Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting. DBX04 (NotRun): Race same operation twice, then reuse its key with changed content. Expected: One effect, one stable receipt, and a typed collision for changed content; independent Books cannot retrieve each other's receipt. DBX14 (NotRun): Worker A expires, worker B claims and resolves the operation; delayed A attempts to advance progress. Expected: Stale fence is rejected; B's outcome remains unchanged and only one owner effect exists.
