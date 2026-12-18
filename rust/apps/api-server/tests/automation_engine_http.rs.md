# automation_engine_http.rs design contract

**Contract:** TRUST10-003 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/automation_engine_http.rs). Pinned source sampled (34c0c427d99730a65085be0de832a86ac4fe4ff6). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Bind exact occurrence and qualified action identity separately from origin trigger.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationTriggerReplay cannot produce extra accepted effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-003-A1

Two ticks at same fixture occurrence resolve one owner receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
