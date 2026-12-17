# rollback.rs design contract

**Contract:** TRUST6-085 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/policies/lifecycle/rollback.rs). Pinned source sampled (66b048810249d60d9fd3631e1c1fada58f967884). The inspected path traverses a bounded same-scope ancestry candidate.

## Owned behavior

Verify bounded signed same-Book predecessor ancestry and exact target eligibility; publish recovery as governed successor, not historical erasure.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PolicyRollbackAncestorMismatch leaves current policy unchanged. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-085-A1

Well-signed target from another Book is not an admitted ancestor; no activation or history rewrite. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
