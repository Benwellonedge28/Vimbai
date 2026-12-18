# sockets.rs design contract

**Contract:** TRUST7-128 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/sockets.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind current session and approved subscription; recheck permission before disclosures.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StreamScopeRevoked withholds payload. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-128-A1

Revocation between enqueue and output prevents delivery of protected content. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Differentiate process-local connection and durable read state

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `142cf77581848e119d2106f77052f6bd6b341202`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Runtime socket hub

**Typed input and preconditions:** ChannelScope, current admission generation, process instance and counters; pinned hub per process with channel-bound transient senders..

**Required result:** Mark scoped transport observations with process identity, discard unauthorized or stale listeners, and separate frames enqueued from end-device state.

**Failure/no-effect boundary:** Socket or relay count cannot establish remote receipt, replica convergence or cloud-wide completeness.

**Acceptance cases (NotRun):**

- B111-04-A: Two pods with two local clients each do not individually establish four authoritative applied states.
- B111-04-B: Closed connection pruned at relevant probe, with no claim previous queued data was applied.
