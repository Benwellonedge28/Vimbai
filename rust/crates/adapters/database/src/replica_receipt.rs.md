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
