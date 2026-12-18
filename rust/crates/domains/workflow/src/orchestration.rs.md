# orchestration.rs

**Contract:** TRUST5-073 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/src/orchestration.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Prepare durable attempt, dispatch to registered owner under current scope, then resolve owner receipt before advancing Workflow. Clarify pre-effect failure versus ambiguous response.

## Boundary

Workflow owns process state; Runtime coordinates work and effect owners confirm actual outcomes.

## Failure

WorkflowOutcomeUnknown does not reopen owner action under changed key.

## Acceptance fixture TRUST5-073-A1

Effect commits after dispatch but reply disappears; orchestration advances only after original receipt, no duplicate.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
