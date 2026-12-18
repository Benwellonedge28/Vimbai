# identity_http.rs design contract

**Contract:** TRUST7-007 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/identity_http.rs). Pinned source sampled (1acc2be81b9f77af93b561083bf2ec138056ed96). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Exercise synthetic signup, valid and invalid login, inactive identity and foreign scope. Independently inspect actual issued sessions.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityHttpFixtureUnqualified without owner-side checks. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-007-A1

Cross-scope and inactive cases produce zero qualified sessions. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
