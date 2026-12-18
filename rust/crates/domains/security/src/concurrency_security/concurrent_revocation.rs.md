# concurrent revocation.rs

**Contract:** TRUST5-051 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/concurrency_security/concurrent_revocation.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Give protected effect a current revocation predicate with durable ordering relative to publication. Preserve confirmed effects if revocation occurred afterward.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

RevocationOrderUnqualified blocks ambiguous new effect.

## Acceptance fixture TRUST5-051-A1

Test revoke-before-commit vs revoke-after: first blocks, second keeps receipt but can block disclosure.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
