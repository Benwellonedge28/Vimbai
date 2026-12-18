# algorithm_versions.rs design contract

**Contract:** TRUST7-075 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/cryptographic_policy/algorithm_versions.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track edition ranges and exact semantics negotiated at use; preserve historical reader independently from current writer profile.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AlgorithmVersionUnsupported refuses current use and does not reinterpret historic data. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-075-A1

A supported old reader verifies approved legacy evidence without allowing new emission in that version. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
