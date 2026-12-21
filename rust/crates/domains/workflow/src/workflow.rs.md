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


## Frozen parallel join obligations and outcome receipt frontier

### Ownership

This file owns task graph routing and exact prerequisites for an instance join.

### Does not own

This file does not own operator eligibility or the underlying ledger and work effects.

### Invariants

Legacy complete_task reads live definition for routing and accepts a supplied action into stored task status. Qualified instances pin a graph revision; at a split freeze the selected required predecessor set. Join only when each selected predecessor has its required verified result or an authorized terminal skip; timeouts remain incomplete. Editing a definition creates a new revision, not a retroactive path change.

### Integration

~~~text
Approved immutable graph and step receipts
   ↓
Frozen parallel join obligations and outcome receipt frontier
   ↓
Workflow join and successor scheduling
~~~

### Scalability

Record predecessor contributions in bounded pages; partial enumeration cannot satisfy join.

### Determinism

Stable instance, split, selected predecessors and graph revision fix routing independent of event order.

### Resource safety

Use checked input/action mapping and guarded duplicate admission; do not trust arbitrary status strings.

### Errors

BranchCoverageUnknown, OutcomeMissing, GraphRevisionMismatch.

### Serialization

Instance/graph/join ids, required predecessor outcome set, dispositions and receipt identities.

### Testing

**Proposed; NotRun.** Two selected paths X and Y: X confirms, Y times out. Join stays waiting with one confirmed result, regardless of callback order or later graph edit.
