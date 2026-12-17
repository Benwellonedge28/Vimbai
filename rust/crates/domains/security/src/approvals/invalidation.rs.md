# invalidation.rs

**Contract:** TRUST5-046 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/approvals/invalidation.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Evaluate stale policy, payload, scope and actor generation changes against pinned original approval. Retain revoked historical proof without forwarding for execution.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ApprovalInvalidated prevents new protected effect.

## Acceptance fixture TRUST5-046-A1

Payment draft approved at generation 1 and amount edits create generation 2; old approval stays auditable but unusable.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
