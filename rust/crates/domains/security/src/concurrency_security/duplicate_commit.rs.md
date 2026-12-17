# duplicate commit.rs

**Contract:** TRUST5-053 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/concurrency_security/duplicate_commit.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Resolve same original scoped attempt and intent via owner receipt; detect incompatible original identifiers even after worker restart.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

DuplicateIntentConflict for changed semantics; unknown is not retryable as new effect.

## Acceptance fixture TRUST5-053-A1

Lose reply after commit, retry twice and compare owner durable effect count of one.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
