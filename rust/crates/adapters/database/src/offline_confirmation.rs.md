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
