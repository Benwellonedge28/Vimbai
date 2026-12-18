# engagement.rs

**Contract:** TRUST5-007 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/engagement.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve Book-scoped engagement and findings at current boundary; bind mutation revisions and projected opinions to exact checked finding versions.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

EngagementRevisionConflict has no overwrite.

## Acceptance fixture TRUST5-007-A1

Two changes race from same revision: one accepted, winner’s finding remains.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
