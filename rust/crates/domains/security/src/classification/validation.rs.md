# validation.rs design contract

**Contract:** TRUST6-066 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/classification/validation.rs). Pinned source sampled (8b6c1c696092a736debcabfcc848805e12b72d45). Shared identifier validation and distinct unknown-classification refusal are visible.

## Owned behavior

Use canonical identifier validation; separate malformed syntax from valid but unknown registered identifiers with existing compatibility responses retained. Neither yields a comparison or clearance.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ClassificationNotQualified yields typed refusal; no fallback rank. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-066-A1

Valid unknown and malformed identifier both lack authorization while authorized diagnostic can identify distinct reason. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
