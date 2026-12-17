# expiration.rs

**Contract:** TRUST5-045 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/approvals/expiration.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Evaluate approval validity against trusted current time and exact policy duration, preserving distinct expiry and unqualified clock classifications.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ApprovalTimeUnverified prevents protected action.

## Acceptance fixture TRUST5-045-A1

At first instant outside validity, approval ceases qualifying; unavailable time also cannot admit.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
