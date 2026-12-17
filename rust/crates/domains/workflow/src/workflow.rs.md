# workflow.rs

**Contract:** TRUST5-075 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/src/workflow.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Pin workflow edition and exact requested transition, evaluate prerequisites and persist typed progress against expected current revision.

## Boundary

Workflow owns process state; Runtime coordinates work and effect owners confirm actual outcomes.

## Failure

WorkflowRevisionConflict preserves prior state and valid parallel independent instances.

## Acceptance fixture TRUST5-075-A1

Same instance receives competing end states; exactly one transition and full provenance.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
