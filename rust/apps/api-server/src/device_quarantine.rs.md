# device_quarantine.rs design contract

**Contract:** TRUST7-001 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/device_quarantine.rs). Pinned source sampled (b005e91c314403eb95cc9f586f4043c487c3df41). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Resolve authoritative device incarnation and current scoped quarantine policy; carry provenance through route.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

QuarantineContextUnqualified cannot remove protection. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-001-A1

Same device name in two scopes does not allow release under stale proof. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
