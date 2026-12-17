# mfa_auth_http.rs design contract

**Contract:** TRUST7-008 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/mfa_auth_http.rs). Pinned source sampled (82ca51060db76e709ebd3f0993c7785bc1511fba). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Verify continuation and access token roles, factor expiry and concurrent consumption against owner issuance evidence.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MFAReplayRegression if duplicate opens a second session. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-008-A1

Race one valid challenge and replay; at most one consumption/effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
