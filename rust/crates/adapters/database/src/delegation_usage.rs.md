# delegation_usage.rs design contract

**Contract:** TRUST7-011 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/delegation_usage.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Atomically bind usage to exact admitted grant, allowance and original operation; current decisions remain external.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DelegationUsageDenied or conflicting replay consumes nothing. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-011-A1

Race two uses of final unit; one consumes, repeating original consumes no extra unit. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
