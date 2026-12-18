# agreement.rs design contract

**Contract:** TRUST9-063 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/agreement.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin exact scoped agreement version and effective interval plus governing approval. Parsed bytes alone do not authorize use.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipAgreementUnapproved leaves allocations nonoperative. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-063-A1

Historic ratio may be shown for prior cut but cannot govern a later approved period automatically. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
