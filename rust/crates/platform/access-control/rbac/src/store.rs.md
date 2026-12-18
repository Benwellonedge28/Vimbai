# store.rs

**Contract:** TRUST5-084 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/store.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Retain existing RbacStore projection without treating it as final Security decision. Read roles and assignments under one scoped revision.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

RbacEvidenceIncomplete refuses qualified grant.

## Acceptance fixture TRUST5-084-A1

Actor with multiple Books sees applicable scope only and legacy projection cannot dispatch effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
