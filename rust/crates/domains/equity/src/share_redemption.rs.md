# share_redemption.rs design contract

**Contract:** TRUST8-079 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/share_redemption.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind eligible holdings and authorized redemption decision to effective time, transfer status and exact consideration. Recheck current record before owner dispatch.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ShareRedemptionConflict prevents duplicate redemption. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-079-A1

Two requests against same redeemed share yield at most one final resolved disposition. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
