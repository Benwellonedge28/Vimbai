# tests.rs design contract

**Contract:** TRUST8-124 · **Owner lane:** Access Control · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/tests.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Test hierarchy cycles, scoped matching, expiry and priority separately from operative decision composition.

## Boundary and compatibility

Permission facts do not replace the exact current Security decision or downstream owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RbacGraphRegression if cycle publishes or foreign role contributes. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-124-A1

A valid parent chain contributes once; stale/cyclic replacement cannot change current qualified graph. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
