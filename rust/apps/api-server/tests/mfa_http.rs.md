# mfa_http.rs design contract

**Contract:** TRUST7-009 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/mfa_http.rs). Pinned source sampled (007a78fe2f3ed513aa8a7c55f0b4ba2e0e5e38b0). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Test exact current principal, factor enrollment, recovery and revocation paths with synthetic identities.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MfaEnrollmentScopeMismatch must preserve existing binding. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-009-A1

Authorized user remains enrolled after rejected foreign or stale factor replacement attempts. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
