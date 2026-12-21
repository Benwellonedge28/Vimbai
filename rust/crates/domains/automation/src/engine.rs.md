# engine.rs design contract

**Contract:** TRUST7-057 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/engine.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Capture immutable qualified trigger and exact intent; dispatch only after current admission.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationTriggerAmbiguous leaves no dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-057-A1

Repeat same trigger with fixed date and ID: one logical effect attempt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Do not turn local rule evaluation into durable dispatch

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0cb80895b7e4709c6449eb48514fb42d12c2fea6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation domain and worker store

**Typed input and preconditions:** RuleVersion, BookScope, exact evaluation snapshot and execution ref; pinned engine holds caller-owned state and separate Book contexts..

**Required result:** Return typed evaluation and qualified requested effects; claim and owner commitment are separate durable operations.

**Failure/no-effect boundary:** Engine success or recreation does not create committed receipt or imply safe replay.

**Acceptance cases (NotRun):**

- B111-23-A: Two independent synthetic Book configurations retain isolated results.
- B111-23-B: After crash, new engine resolves original durable state without minting successor occurrence.


## Schedule occurrence admission versus execution attempts

### Ownership

This file owns exactly one qualified logical occurrence plus append-only execution attempts.

### Does not own

This file does not own performing business effects, granting approvals, or confirming externally scheduled effects.

### Invariants

Legacy trigger creates pending and started rows under separate IDs. Qualified scheduling binds both to one occurrence keyed by schedule edition and intended instant under the approved clock policy. Replaying downtime cannot duplicate the occurrence. Two ambiguous wall-time readings must resolve via the pinned offset/fold policy, never via the worker clock or task name.

### Integration

~~~text
Schedule edition and resolved time occurrence
   ↓
Schedule occurrence admission versus execution attempts
   ↓
Pending task queue and eligible runners
~~~

### Scalability

Resume occurrence scan in bounded windows with deterministic cursor and explicit late handling.

### Determinism

Persist resolved occurrence UTC and scheduled local policy plus original operation; distinguish attempt ids.

### Resource safety

Guard admission with current schedule authority; stale worker ownership cannot change occurrence disposition.

### Errors

OccurrenceTimeUnresolved, AdmissionConflict, ScheduleRevoked.

### Serialization

Schedule/task/occurrence IDs, intended local representation, UTC, zone edition and current attempt refs.

### Testing

**Proposed; NotRun.** Duplicate timer notifications for the same resolved instant create one pending logical occurrence even if restart makes a new attempt. No downstream effect follows merely from admission.


## Candidate 122: future-split facade boundary (NotRun)

The future engine facade groups declared command and configuration profiles, observed event/state/transition/decision and result descriptions, recovery and legacy evidence categories. It does not execute a command, confer authority, create an effect or classify an owner outcome as confirmed. Existing flat engine.rs remains sole active implementation root with unchanged public paths until a separately reviewed future migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1207): automation_engine.rs, engine_command.rs, engine_configuration.rs, engine_context.rs, engine_decision.rs, engine_effect.rs, engine_error.rs, engine_event.rs, engine_recovery.rs, engine_result.rs, engine_state.rs, engine_transition.rs, legacy/mod.rs.

**Proposed file-specific acceptance (NotRun).** An inert hypothetical engine record contains declared command C1, proposed transition T1, reported result unknown and absent external owner receipt. The catalogue keeps command, transition, state and result-field descriptors distinct and leaves all owner outcomes unknown; enumeration creates no operation or execution.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the engine module surface contract for Automation `engine`. The planned target `src/engine/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 1207.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `automation_engine.rs`, `engine_command.rs`, `engine_configuration.rs`, `engine_context.rs`, `engine_decision.rs`, `engine_effect.rs`, `engine_error.rs`, `engine_event.rs`, `engine_recovery.rs`, `engine_result.rs`, `engine_state.rs`, `engine_transition.rs`, `legacy/`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](engine.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
engine module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible engine module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
