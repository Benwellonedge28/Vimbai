# journal_security.rs design contract

**Contract:** TRUST7-012 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_security.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify scope, policy and current generation at journal persistence boundary, no role inference.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalAuthorityStale causes zero append. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-012-A1

Revoke between review and serialization, no new accepted receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Bind current authorization to one scoped command digest

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f8fe7b00e549db25025228c68e17d0a60d21ecc4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security decision and journal commit boundary

**Typed input and preconditions:** Book, maker, authority revision, exact command hash and operation digest with optional approval and attachment; pinned binds approvals and separate evidence..

**Required result:** Maintain command/effect binding across resume; change to draft requires new decision under current policy.

**Failure/no-effect boundary:** A compatible business label or old approval is not valid for a changed payload.

**Acceptance cases (NotRun):**

- B111-16-A: Unchanged authorized command applies according to exact scoped evidence.
- B111-16-B: Regular draft revision before dispatch refuses outside original approval and no new post.
