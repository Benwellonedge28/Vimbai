# Ownership

This file owns eleven proposed Projects execution-readiness scenarios across the first approved design families.

# Does not own

This file does not own production approval, actual project outcomes, physical work execution or financial verification.

# Invariants

Run with synthetic authorized Book scope and fixed revisions, checking original IDs and accepted evidence with owners independently.

# Integration

```text
Scoped project fixtures and owner evidence
   ↓
Projects implementation acceptance harness
   ↓
Verified operational state or explicit unresolved outcome
```

# Scalability

No semantic limit is imposed on number of activities or work packages. Include a bounded traversal with explicit incomplete coverage and stable continuation.

# Determinism

Use fixed calendars and controlled event order, repeating each concurrency-sensitive fixture under replay and stale revision.

# Resource safety

Use isolated fixtures without external work, procurement, payment or actual project change. Do not include personal or confidential facts in fixtures.

# Errors

Record Pass, Failed, Blocked and NotRun independently. A successful workflow runner is not evidence of any actual work or posting.

# Serialization

Persist exact quantities, dates and policy IDs with approved display. Keep observed and accepted amounts distinct.

# Testing

## Handoff qualification

PRJ112-02 distinguishes stale charter approval from approval of the revised scope. Replaying a qualified registration recovers one registration, not another approved charter. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: 461 Accounting, 52 Costing, 9 Workflow library tests passed. Projects has no executable crate there; these cases are proposed, not run.

## PRJ112-01

**Foundation | NotRun.** Two distinct Books name a project Bridge. Reject cross-Book lookup and keep independent stable IDs. After losing a response to an accepted mutation, reconcile the original effect only.

## PRJ112-02

**Initiation | NotRun.** Approval for charter revision 3 excludes revision 4 with changed scope. Reject registration on the stale approval; a valid new approval registers one project even after replay.

## PRJ112-03

**Lifecycle | NotRun.** Suspend after accepted progress. Retain observed progress, block new work release and require current authority and prerequisites before resumption; a stale approved resume must not override cancel.

## PRJ112-04

**Planning | NotRun.** Cost assumptions and work scope use different revisions. Flag incompatibility and keep prior approved plan. A complete candidate still cannot start execution without release.

## PRJ112-05

**Work Breakdown | NotRun.** Moving parent A below its child B is rejected without state change. Replacing an unelaborated planning package preserves old scope and accepted leaf work exactly once.

## PRJ112-06

**Activities | NotRun.** An activity displays 100% but mandatory checklist evidence is pending. It may be submitted but not accepted. Scheduler restart does not duplicate the recurring occurrence.

## PRJ112-07

**Dependencies | NotRun.** An approved A→B→C chain rejects C→A before mutation. A hidden external predecessor leaves the dependent path unresolved rather than reporting no predecessors.

## PRJ112-08

**Scheduling | NotRun.** With an uninterrupted working calendar, FS A duration 2 and B duration 3 yields completion at time 5, both on the critical path for this simple fixture. Approved cutoff 4 yields an infeasible deadline, not rewritten durations. Incremental results must match full rebuild.

## PRJ112-09

**Execution | NotRun.** Ten units were planned, nine reported and seven accepted. Track them separately. Start requires release; losing reply after accepting seven resolves the original identity, not another seven.

## PRJ112-10

**Progress | NotRun.** Under equal accepted physical units, seven accepted out of ten approved gives 70%; nine reported but not all accepted does not give 90%. Preserve comparison when the denominator later changes by approved revision.

## PRJ112-11

**Changes | NotRun.** An approved change for baseline A conflicts after independently approved baseline B becomes active. Never apply it by rebuilding against B silently. Retain both versions and requalify the dependent schedule and cost evidence.
