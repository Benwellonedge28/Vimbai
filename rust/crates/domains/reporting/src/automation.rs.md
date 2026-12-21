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


## Candidate 122: future owner-local module boundary (design-only; NotRun)

The live flat source `src/automation.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/reporting/REPORTING-DESIGN.md` line 1819; direct owner-local child documentation verified: automation_context.rs, automation_definition.rs, automation_registry.rs, triggers/mod.rs, execution/mod.rs, lifecycle/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Automation catalogue keeps context, request, trigger, run and lifecycle descriptors linked by original operation/reference ID. Reading a stored run label cannot execute, cancel or deliver a report.

Proposed acceptance (NotRun): Two hypothetical automation contexts share display title and route to distinct report editions; one run metadata says complete but lacks an artifact pointer. Reader displays context and run status separately without invoking a scheduler or transmitting a document.

Named existing case: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#h` (NotRun).

### Ownership

This file owns the automation module surface contract for Reporting `automation`. The planned target `src/automation/mod.rs` appears in the [pinned master](../REPORTING-DESIGN.md) at source line 1819.

### Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

### Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Expose only declared child interfaces: `automation_context.rs`, `automation_definition.rs`, `automation_registry.rs`, `execution/`, `lifecycle/`, `triggers/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](automation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved report edition and current scoped recipients
   ↓
automation module surface
   ↓
qualified delivery handoff and status review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

### Scalability

No semantic limit is imposed on eligible automation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [H](../REPORTING-ACCEPTANCE-155.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
