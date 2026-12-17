# protected_sharing.rs design contract

**Contract:** TRUST7-003 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/protected_sharing.rs). Pinned source sampled (00860b1e6d091d4f4e123dccbd93bde1e657ffdd). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Bind exact intended action, Book, recipient and expected revision to current scope and Security decision; owner records durable outcome.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookSharingIntentChanged blocks old approval. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-003-A1

Alter recipient after review; no new approved share. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
