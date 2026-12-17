# admission_control.rs design contract

**Contract:** TRUST6-091 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/resource_security/admission_control.rs). Pinned source sampled (0799b935ed240ffb914478244fba07fc39d7c408). The inspected function uses bounded reading and an explicit byte-budget refusal.

## Owned behavior

Preserve bounded reading with one-byte overflow detection and distinguish complete buffer from failure. Only verified complete input proceeds to consumers.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ByteBudgetExceeded or invalid configured bound refuses interpretation and publication. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-091-A1

With configured limit B, exact B qualifies; B+1 and injected I/O fault produce no accepted document or effects. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
