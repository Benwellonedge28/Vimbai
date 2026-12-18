# role.rs

**Contract:** TRUST5-083 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/role.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate role hierarchy, current scope, no cycles, budget and deduplicated contributions under exact graph revision.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

InvalidRoleHierarchy leaves current graph unchanged.

## Acceptance fixture TRUST5-083-A1

Diamond inheritance contributes once; activating cyclic candidate fails.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
