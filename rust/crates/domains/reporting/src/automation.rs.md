# automation.rs design contract

**Contract:** TRUST7-069 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/automation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind scheduled generation to approved cut and stable run ID; distinguish missed schedule from current ledger cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportRunPending when cut not qualified. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-069-A1

After missing interval, do not substitute wall clock for historical closed cut. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Bind each occurrence to one durable result

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c1843fbcebe8aa3251f59271d4ce688c00af5fed`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting recurrence semantics; Runtime execution and fence; Documents materialization.

**Typed input and preconditions:** Scoped TemplateRevision, ScheduleRevision, time zone rules version, planned instant, OccurrenceId, attempt lease and digest.

**Required result:** Persist schedule against supplied scoped template and progress each admitted occurrence once. Retain exact report receipt so replay never generates duplicate publication. Report job state and delivery state separately.

**Failure/no-effect boundary:** Template or permission is missing, lease expired, schedule revision paused or stale: no new publication. Already committed artifacts remain immutable.

**Acceptance cases (NotRun):**

- B104-20-A: Following a crash after publish, same occurrence returns original artifact with no second publication or event.
- B104-20-B: Pause commits before staged worker publish: worker fails fence check without altering prior history.


## Scheduled report watermark and replay

### Ownership

This file owns qualified scheduled generation and its source-coverage frontier.

### Does not own

This file does not own publishing, source event sequencing, or ledger effects.

### Invariants

Legacy run defaults missing templates to empty sections and updates schedule last_run after report creation. Protected run pins exact template edition and required source frontier; a received event beyond a gap does not qualify the report. Replay repairs scheduler checkpoint from existing run without changing issued content.

### Integration

~~~text
Scoped schedule occurrence and owner event receipts
   ↓
Scheduled report watermark and replay
   ↓
Generated report staging and reconciliation
~~~

### Scalability

Page each required source separately and preserve holes until receipts prove continuity.

### Determinism

Use stable occurrence and pinned template/source revisions, with original-run lookup on restart.

### Resource safety

Do not dispatch during verification or turn missing inputs into qualified empty content.

### Errors

TemplateMissing, SourceCoverageGap, RunOutcomeUnknown.

### Serialization

Occurrence ID, template edition, source frontier and generated artifact ref.

### Testing

**Proposed; NotRun.** Event 7 repeats, 9 arrives before 8. Record 7 once and stop at 7; closing the gap only enables a later edition.
