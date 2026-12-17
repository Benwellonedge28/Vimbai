# compliance.rs design contract

**Contract:** TRUST8-117 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/compliance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Evaluate scoped evidence against explicitly declared edition, distinguish prepared from acknowledged filing, no assumed submission.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FilingReceiptUnavailable remains prepared. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-117-A1

A local readiness pass with absent official acknowledgment does not imply filing. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
