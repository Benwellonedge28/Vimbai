# default deny.rs

**Contract:** TRUST5-058 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/evaluation/default_deny.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

When no positive policy applies under complete context, return deny; distinguish missing mandatory inputs as indeterminate and never synthesize eligibility.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

DecisionIndeterminate blocks on missing mandatory input.

## Acceptance fixture TRUST5-058-A1

Unmatched complete context and failed evidence provider both block protected action but authorized review can distinguish.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
