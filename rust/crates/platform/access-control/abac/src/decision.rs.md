# decision.rs

**Contract:** TRUST5-077 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/decision.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Evaluate bounded qualifying comparisons, preserving deny, required approvals, warnings and applicable defaults distinctly.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacEvidenceIndeterminate blocks positive use.

## Acceptance fixture TRUST5-077-A1

Deny dominates allow; exhausted budget cannot create positive result.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
