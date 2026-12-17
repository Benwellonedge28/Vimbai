# operator.rs

**Contract:** TRUST5-078 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/operator.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Keep comparison behavior and arity compatibility; qualify exact typed operands through approved schema with explicit invalid vs false.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacOperandUnqualified cannot fall through to permit.

## Acceptance fixture TRUST5-078-A1

Replace numeric fact with equal display string: required predicate becomes unqualified.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
