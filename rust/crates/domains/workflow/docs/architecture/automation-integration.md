# Automation integration

**Contract:** TRUST4-WF-02 · **Owner lane:** Workflow · **Status:** Proposed; runtime verification NotRun.

**Source:** [83. Documentation directory, line 3232](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3232). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind automation trigger to a stable authorised event and workflow definition edition. Resolve duplicates against original invocation; current authority is required for downstream effects.

## Authority and compatibility

Workflow owns approved process definitions and durable progress; Runtime supplies scheduling, Security owns authorization and effect owners issue outcomes.

Bind all running instances to original process edition. Preserve historical outcomes and evidence through explicit successors.

## Failure and recovery contract

TriggerNotEligible if definition inactive or initiating scope absent.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-WF-02-A1)

Replay same event with a later delivery timestamp and verify one workflow instance.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
