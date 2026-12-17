# offline_journal.rs design contract

**Contract:** TRUST7-015 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/offline_journal.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep provisional records and exact device incarnation/sequence separate from owner-confirmed journal and receipts.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ProvisionalAcknowledgmentUnqualified cannot clear pending. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-015-A1

Restart after provisioning then reconcile once by original receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Resume staging under the original pending identity

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `77653b59d00c62b012d368e0f429e4ee0d049b00`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline journal store, not posting owner

**Typed input and preconditions:** Book/device scope, enrollment, lease+sequence, pending ID and immutable sealed payload digest; pinned supports resumable provisional staging..

**Required result:** Exact staging retry resolves original pending receipt and checkpoint without additional sequence or authority effect.

**Failure/no-effect boundary:** Changed evidence on same identity refuses without replacing original. Stage is never Posted.

**Acceptance cases (NotRun):**

- B111-11-A: Identical staging across interrupted reply returns same pending identity.
- B111-11-B: Altered digest for original slot conflicts and leaves pending data unchanged.
