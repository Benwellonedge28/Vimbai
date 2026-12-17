# idempotency contract.rs

**Contract:** TRUST5-069 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/transaction_security/replay/idempotency_contract.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Resolve exact original scope, identity, intent and canonical owner outcome. Preserve unresolved state and operation alias compatibility only under qualified mapping.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

IdempotencyIdentityMismatch for changed effect at same key.

## Acceptance fixture TRUST5-069-A1

Repeated exact attempt yields original receipt; new intent cannot reuse known key.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
