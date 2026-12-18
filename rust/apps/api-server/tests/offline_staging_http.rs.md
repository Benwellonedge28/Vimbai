# offline_staging_http.rs design contract

**Contract:** TRUST8-022 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/offline_staging_http.rs). Pinned source sampled (d176a808df69d30e8cf954e9856340c1c79ceb37). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Exercise fault before and after authoritative apply using original scoped intent and captured durable state.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OfflineStagingConformanceIncomplete without effect oracle. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-022-A1

Database ACK lost after commit resolves original outcome, no duplicate; incomplete staging never publishes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Independent receipt test dimensions

[Review scope](../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `d176a808df69d30e8cf954e9856340c1c79ceb37`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API fixture asserts exact host/scope and receipt behavior; a mock alone is not production storage proof.

**Typed input and preconditions:** CandidateDigest, RouteFixture, CurrentGrant, ExpectedEffect, AdapterTelltale.

**Required result:** Keep existing route contracts and add distinct assertions for provisional, signed and durable outcomes.

**Failure/no-effect boundary:** Do not report passing end-to-end from matched mocked HTTP status.

**Acceptance cases (NotRun):**

- B101-16-A: Wrong Book and generation reject without receipt details.
- B101-16-B: Loss after owner acceptance resolves original and writes no second effect in real adapter fixture.
