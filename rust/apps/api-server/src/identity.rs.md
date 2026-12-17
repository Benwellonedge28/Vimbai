# identity.rs design contract

**Contract:** TRUST7-002 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/identity.rs). Pinned source sampled (f78323dae2e34b7983d11a377788a7b7db635280). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Bind enrollment, authentication and continuation to current scoped Platform Identity evidence; no HTTPS route acceptance can issue implicit authorization.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityContinuationNotAuthorized cannot use privileged operations. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-002-A1

HTTP sign-in returning factor continuation must not create protected effects. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
