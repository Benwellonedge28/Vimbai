# permission.rs

**Contract:** TRUST5-082 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/rbac/src/permission.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve legacy parser; qualified action and resource use registered vocabulary and admitted alias/wildcard mappings at exact revision.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

PermissionUnknown supplies no match under qualified path.

## Acceptance fixture TRUST5-082-A1

Unregistered operation matches broad parser syntax but emits no positive permission evidence.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
