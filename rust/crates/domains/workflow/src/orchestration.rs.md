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


## Simulated orchestration and explicit cancellation outcome

### Ownership

This file owns orchestration outcome projection over exact requested steps.

### Does not own

This file does not own running remote services from simulation or inferring compensation.

### Invariants

Legacy run records steps completed with requests_sent zero. Qualified views present as recorded simulation and never as dispatched. Cancellation prevents future work but retains already applied owner receipts; compensation is a new separately authorized operation with an independent result, never inferred from legacy compensation labels.

### Integration

~~~text
Immutable plan and owner receipts
   ↓
Simulated orchestration and explicit cancellation outcome
   ↓
Operators and audit history
~~~

### Scalability

Maintain paged step results at a frozen run revision with explicit pending/unknown lanes.

### Determinism

Bind selected step and operation IDs to plan revision and original outcome.

### Resource safety

Use no live network in the simulator; refuse unsupported capability before dispatch.

### Errors

SimulationOnly, EffectUnknown, CompensationNotConfirmed.

### Serialization

Run revision, step outcome category, independent owner receipt and separate cancellation/compensation refs.

### Testing

**Proposed; NotRun.** Two locally completed steps and zero requests appear as simulated. A later qualified cancelled run with one confirmed step still shows that applied effect and no automatic reversal.
