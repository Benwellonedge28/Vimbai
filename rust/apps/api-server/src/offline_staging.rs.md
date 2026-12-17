# offline_staging.rs design contract

**Contract:** TRUST8-010 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/offline_staging.rs). Pinned source sampled (6ca532024724583a0c6dd1f8fe0584cce0fa6976). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Stage provisional exact original intent, scope, device generation and attachment coverage; transport success is not journal acceptance.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StagedEvidenceIncomplete leaves pending or refuses explicitly. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-010-A1

Interrupt upload, restart: no false publication or missing original work. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Preserve legacy effect route distinction

[Review scope](../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `6ca532024724583a0c6dd1f8fe0584cce0fa6976`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API hosts existing journal routes; a new inert draft router is a distinct proposed boundary.

**Typed input and preconditions:** RouteKind, HostMode, VerifiedScope, DeviceGeneration, LeaseDigest, EnvelopeKind.

**Required result:** Keep legacy aliases and controlled routing; typed inert envelope must not use journal stage or confirm paths.

**Failure/no-effect boundary:** Legacy ACK/status and draft acceptance cannot certify durable posting for same amount.

**Acceptance cases (NotRun):**

- B101-15-A: Disabled inert feature sends zero requests to journal paths.
- B101-15-B: A matching authorized owner posting receipt can be adopted only under its own original posting ID.
