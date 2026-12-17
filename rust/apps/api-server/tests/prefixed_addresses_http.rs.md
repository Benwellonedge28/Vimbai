# prefixed_addresses_http.rs design contract

**Contract:** TRUST11-021 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/prefixed_addresses_http.rs). Pinned source sampled (a9127d8ad785aaa292e54cc0cd3d9d2c9397556f). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Verify approved prefix changes routing, not authorization, scope or limits.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PrefixedRouteAmbiguous must refuse. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-021-A1

Canonical and approved alias produce same safe decisions for valid and denied users. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
