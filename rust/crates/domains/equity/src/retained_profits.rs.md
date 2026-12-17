# retained_profits.rs design contract

**Contract:** TRUST8-075 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/retained_profits.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

View exact opening, qualified profit and disbursement movements at one cut under policy; no payout instruction or cash custody.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RetainedProfitCutMismatch prevents qualified balance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-075-A1

Dividend intention cannot reduce certified retained value without accepted source evidence. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
