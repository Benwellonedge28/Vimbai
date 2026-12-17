# subscription model

**Batch 060 implementation handoff reconciliation.** Keep event listener registration/cursors independent from commercial term, billing evidence and product capability. See [operation contracts](../../../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed / NotRun.** [Named master path, line 3071](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L3071); pinned Git blob 1fe6d47a853e8f5df8efca02328cf3e702fbf5c4. [Reconciled owner design](../../PLATFORM-EVENTS-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Subscription grant binds subscriber, scope, projection and capability epoch

## Ownership and preservation

Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A changed filter cannot reuse another projection's pending frames.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
