# assignment.rs

**Contract:** TRUST5-081 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/assignment.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve compat assignment, organisation, role and expiry fields; qualify current scope and revision before active evidence. Convert sentinel zero only through explicit legacy mapping.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AssignmentScopeMismatch refuses qualified grant and preserves revision.

## Acceptance fixture TRUST5-081-A1

Foreign role at same ID is refused; assignment is valid before but not at expiry.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
