# webhooks_http.rs design contract

**Contract:** TRUST9-020 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/webhooks_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare authorized egress destination, redaction and retry identity with owner audit.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WebhookHttpEgressDenied must emit no unapproved request. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-020-A1

Decline unauthorized redirect and replay exact receipt without duplicate logical delivery. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Test recipient scope and independent status evidence

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d65e8713c5faaac3ce0e35be46cca161d4a57d9d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API webhook qualification suite

**Typed input and preconditions:** Pinned endpoint registration and dispatch trail test; synthetic consenting endpoint roles, scoped operation and attempt list..

**Required result:** Exercise sender through local mock only. Verify original digest and attempt receipt with no unrequested live send, and preserve historical response shape.

**Failure/no-effect boundary:** An API success cannot certify actual external recipient or a committed financial effect.

**Acceptance cases (NotRun):**

- B111-08-A: Mock refusal persists exactly one failed attempt and leaves original event intact.
- B111-08-B: Eligible mock acceptance of scoped event records Accepted without inventing a terminal receipt.
