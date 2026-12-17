# discovery.rs design contract

**Contract:** TRUST6-118 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/discovery.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Treat discovery as scoped unverified metadata until configured issuer/provider validation succeeds.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DiscoveryBindingUnqualified cannot auto-enroll issuer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-118-A1

Change issuer while alias unchanged: no new trusted session evidence. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
