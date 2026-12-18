# events.rs design contract

**Contract:** TRUST7-125 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Carry term edition, original operation ID and owning provenance; event delivery does not establish financial effect.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventSchemaUnsupported refuses missing critical semantics. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-125-A1

Equal correlation labels in two scopes remain distinct. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Bind event to owner effect and eligible subscription

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9f92a84ea3cb587419b38efb4333b9f07f62b102`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Event bus owns event record; originating domain alone attests effect

**Typed input and preconditions:** BookScope, OwnerEffectReceipt, EventId/type/version, payload digest and target subscription snapshot; pinned stores event before fan-out and preserves per-attempt records..

**Required result:** Maintain one scoped stored event and independently record each eligible attempt; version authenticated owner evidence before using event downstream for protected operation.

**Failure/no-effect boundary:** Neither store success nor transport failure proves any consumer effect. Events absent trusted originating receipts remain advisory to financial consumers.

**Acceptance cases (NotRun):**

- B111-01-A: Subscriber unavailable leaves event and immutable failed attempt without undoing source effect.
- B111-01-B: Two same-named events across distinct scopes do not resolve one another or share subscription.
