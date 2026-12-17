# execution.rs design contract

**Contract:** TRUST7-058 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/execution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record queued, dispatched and owner-known outcomes separately with exact original key.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationOutcomeUnknown requires original resolution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-058-A1

Lost acknowledgement does not produce a fresh write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Separate attempt status and independent owner outcome

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dddd3ae1fefc37950dd8152ea8e0b837d77ba21b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation execution log and effect owner

**Typed input and preconditions:** OccurrenceId, child AttemptId, original owner operation, events and receipt; pinned attempt states start/complete/fail distinct from stub..

**Required result:** Append attempt history without rewriting effect; retry under policy only after known noncommit or idempotent authoritative resolution.

**Failure/no-effect boundary:** Failed attempt label cannot prove downstream absence of effect.

**Acceptance cases (NotRun):**

- B111-25-A: Interrupted call stays Unknown while owner query inaccessible.
- B111-25-B: Proven noncommit hands off approved retry under same semantic owner operation.
