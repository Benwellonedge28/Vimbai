# organisations_http.rs design contract

**Contract:** TRUST7-010 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/organisations_http.rs). Pinned source sampled (5d1fa950a551e97d0c888fd6b885f130036ca5fb). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Verify exact organization IDs, scope-filtered permissions and state changes independent of display aliases.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OrganisationHttpIsolationRegression on foreign mutation or existence disclosure. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-010-A1

Same aliases in distinct organisations: only qualified route sees or changes its member state. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
