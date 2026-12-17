# journal_admission.rs design contract

**Contract:** TRUST6-010 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_admission.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind accepted Book and exact journal payload plus current preconditions at commit boundary.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalFenceStale leaves no accepted journal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-010-A1

Revoke qualification after stage before owner conditional write, then verify no committed receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Validate effective Book ownership and membership at commit

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `55cef9dfd2b23203a041e7370e107d1e6f88bc9f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy authorities provide evidence; store checks fence

**Typed input and preconditions:** Organization or direct Sync membership, current generation, Book and operation evidence; pinned record fences compare scoped stored fields..

**Required result:** Recheck chosen applicable owner path in durable admission, honoring unchanged membership only when it remains authoritative.

**Failure/no-effect boundary:** No fallback to formerly valid evidence after ownership change.

**Acceptance cases (NotRun):**

- B111-15-A: Current active organization membership supports the applicable attached Book route.
- B111-15-B: Scope ownership changes between planning and admission; stale evidence produces no journal or reroute.
