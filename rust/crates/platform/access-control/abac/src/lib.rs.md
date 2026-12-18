# lib.rs design contract

**Contract:** TRUST8-121 · **Owner lane:** Access Control · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose scoped policy facts and negotiated compatibility separately; Security remains protected decision owner.

## Boundary and compatibility

Permission facts do not replace the exact current Security decision or downstream owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AbacProfileUnsupported no operative permit. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-121-A1

Legacy facade rendering cannot dispatch protected effect by itself. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
