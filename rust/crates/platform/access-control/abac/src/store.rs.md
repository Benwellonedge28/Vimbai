# store.rs

**Contract:** TRUST5-080 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/store.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve caller-owned facade and approved default only within exact profile. Stage candidate and publish under authorized CAS.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacPolicyRevisionStale leaves prior rules active.

## Acceptance fixture TRUST5-080-A1

Evaluate stale revision with current rule set: protected dispatch absent, historical rendering permitted separately.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
