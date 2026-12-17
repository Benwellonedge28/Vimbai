# accounting_standards_http.rs design contract

**Contract:** TRUST10-001 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/accounting_standards_http.rs). Pinned source sampled (84abeae935cffef028e4e2dc314efa02e440f89a). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Verify explicit effective policy edition and jurisdiction profile in qualified scoped fixture.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StandardProfileUnsupported no unstated fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-001-A1

Same chart request on distinct dates selects exact effective edition or refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
