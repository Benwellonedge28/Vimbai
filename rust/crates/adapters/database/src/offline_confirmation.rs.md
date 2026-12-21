# offline_confirmation.rs design contract

**Contract:** TRUST6-014 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/offline_confirmation.rs). Pinned source sampled (6870869779b4b7f26956bbc4cadf5359cf2fb003). Sampled code checks digest, sequence, predecessor and scoped device in confirmation.

## Owned behavior

Bind authoritative journal transition and chain-head update to exact submission, predecessor and verified device proof.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OfflineConfirmationInvalid cannot move head. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-014-A1

Concurrent duplicate produces one outcome; stale predecessor has no append. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Commit signed confirmation and authority effect together

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `6870869779b4b7f26956bbc4cadf5359cf2fb003`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services and authoritative store

**Typed input and preconditions:** Verified submission, device fence, authoritative journal operation ID and exact scope-bound evidence; pinned attaches confirmation inside authoritative journal transaction..

**Required result:** Persist one journal and its confirmation outcome at durable boundary, then respond. Resolve lost reply with original operation receipt.

**Failure/no-effect boundary:** A provisional command implies no confirmation. Actual unknown outcome never authorizes new operation ID.

**Acceptance cases (NotRun):**

- B111-12-A: Eligible synthetic write records one journal with one durable confirmation.
- B111-12-B: Lost response and exact authorized retry returns original result without a second post.


## Original confirmation lookup after lost reply

### Ownership

This file owns replay verification against current device and retained scoped confirmation evidence.

### Does not own

This file does not own transport acknowledgments, duplicate posting or issuance of new writer permission.

### Invariants

An authoritative replay requires exact confirmation identity, sequence and matching original journal evidence. An independently recovered record cannot be substituted if restored or from another scope.

### Integration

~~~text
Original operation lookup and journal evidence
   ↓
Original confirmation lookup after lost reply
   ↓
Durable confirmation resolver
~~~

### Scalability

Read bounded scoped confirmation and retained evidence records without scanning for an equal journal amount.

### Determinism

Resuming the same original submission uses the same sequence and expected evidence identities, not the time of retry.

### Resource safety

Refuse new posting on unresolved reconciliation and do not return a protected confirmation to a no-longer-admitted device.

### Errors

Distinguish changed or missing evidence from a confirmed replay and preserve provider lookup errors.

### Serialization

Keep original sequence, confirmation and journal evidence identifiers and recorded commit time; do not encode a transport ACK as confirmed.

### Testing

Proposed; NotRun. After losing the reply to a committed operation, resolve the original confirmation once without changing journal count; repeat with a matching amount but a different journal evidence ID and require refusal without a second posting.

Provenance: pinned owner source, line 247; original design case `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#S03`.
