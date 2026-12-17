# book_sync_http.rs design contract

**Contract:** TRUST8-019 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/book_sync_http.rs). Pinned source sampled (5df4cdad7426e7280423f51877249388ce275320). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Check staged and authoritative transitions under correct Book mappings, current scope and original receipt.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookSyncHttpIsolationRegression if local ack or foreign ID applies. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-019-A1

Same local ID in different Books; only independently admitted one moves. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
