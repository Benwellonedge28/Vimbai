# webhooks.rs design contract

**Contract:** TRUST6-129 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/webhooks/src/webhooks.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Form authorized scoped delivery intent from approved subscription and source event; delivery receipt is not event authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WebhookSubscriptionStale suppresses claimed delivery. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-129-A1

Revoke subscription before dispatch; zero outbound effects and event evidence preserved. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Classify webhook delivery by observed recipient stage

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `05c88ef0587db53f56b3bace2de118bddd87d696`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Webhook owner and approved transport adapter

**Typed input and preconditions:** EndpointRevision, scope, EventId, payload digest, AttemptId and approved destination; pinned legacy routes record one per eligible endpoint and use Sender boundary..

**Required result:** Keep legacy status as compatibility; new typed states Planned, Attempted, Accepted, Acknowledged or Unknown with matching independent evidence; current explicit dispatch policy required.

**Failure/no-effect boundary:** No external send from this design. Missing response never creates a fresh attempt under new business identity or asserts delivery.

**Acceptance cases (NotRun):**

- B111-06-A: Mock receiver accepts request but supplies no terminal acknowledgement: Accepted only.
- B111-06-B: Disabled endpoint produces no new attempt despite existing events; historical attempt list stays intact.
