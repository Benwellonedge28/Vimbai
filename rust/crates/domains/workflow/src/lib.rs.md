# lib.rs

**Contract:** TRUST5-072 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Export stable process/instance and coordination boundaries without exposing effect authority. Version compatibility for existing orchestration consumers.

## Boundary

Workflow owns process state; Runtime coordinates work and effect owners confirm actual outcomes.

## Failure

WorkflowCapabilityUnsupported refuses unsupported effect profile explicitly.

## Acceptance fixture TRUST5-072-A1

Old consumer call remains interpretable and cannot acquire a newly introduced authorization bypass.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
