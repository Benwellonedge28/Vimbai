# Domain boundaries

**Contract:** TRUST4-WF-05 · **Owner lane:** Workflow · **Status:** Proposed; runtime verification NotRun.

**Source:** [83. Documentation directory, line 3231](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3231). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Workflow owns process definitions and progress; executor grants run leases, Security authorizes protected actions, effect modules issue final receipts. Pass correlation references only.

## Authority and compatibility

Workflow owns approved process definitions and durable progress; Runtime supplies scheduling, Security owns authorization and effect owners issue outcomes.

Bind all running instances to original process edition. Preserve historical outcomes and evidence through explicit successors.

## Failure and recovery contract

UnexpectedEffectOwner refuses a positive response that lacks authoritative receipt.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-WF-05-A1)

Third-party handler says ledger write completed without Ledger Core receipt; task stays unverified.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
