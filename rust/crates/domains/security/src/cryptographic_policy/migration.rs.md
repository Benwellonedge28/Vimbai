# migration.rs design contract

**Contract:** TRUST7-082 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/cryptographic_policy/migration.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Inventory algorithms referenced by historical records; stage explicit profile transition preserving readability and trust decision independently from writer activation.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CryptoMigrationCoverageMissing holds writer cutover. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-082-A1

Missing verified reader for a required older record prevents cutover from hiding that history. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
