# execution.rs design contract

**Contract:** TRUST7-058 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/execution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record queued, dispatched and owner-known outcomes separately with exact original key.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationOutcomeUnknown requires original resolution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-058-A1

Lost acknowledgement does not produce a fresh write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Separate attempt status and independent owner outcome

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dddd3ae1fefc37950dd8152ea8e0b837d77ba21b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation execution log and effect owner

**Typed input and preconditions:** OccurrenceId, child AttemptId, original owner operation, events and receipt; pinned attempt states start/complete/fail distinct from stub..

**Required result:** Append attempt history without rewriting effect; retry under policy only after known noncommit or idempotent authoritative resolution.

**Failure/no-effect boundary:** Failed attempt label cannot prove downstream absence of effect.

**Acceptance cases (NotRun):**

- B111-25-A: Interrupted call stays Unknown while owner query inaccessible.
- B111-25-B: Proven noncommit hands off approved retry under same semantic owner operation.


## Local cancellation versus dispatch outcome

### Ownership

This file owns the local TaskExecution cancellation transition and caller-supplied completion time.

### Does not own

This file does not own transport cancellation, remote effects or rollback evidence.

### Invariants

Legacy cancel sets Cancelled and completed_at without proving an action was stopped. Preserve the original dispatch identity and unresolved outcome independently of local status.

### Integration

~~~text
task cancellation command
   ↓
TaskExecution cancellation record
   ↓
workflow outcome reconciler
~~~

### Scalability

No semantic limit on task history; reconcile one attempt identity at a time without scanning all task logs.

### Determinism

The same completion timestamp and prior record yield the same local cancellation; outcome resolution uses dispatch evidence, not timestamp order.

### Resource safety

Cancellation must not initiate a second dispatch, release remote resources or erase a known applied result.

### Errors

Expose UnknownOutcome while a sent action has no qualified response; absent reply is not evidence of noncommit.

### Serialization

Retain the existing status and completed_at encoding; record the reconciliation outcome and original attempt reference separately.

### Testing

Proposed; NotRun. WA72-06: Given an action dispatched before cancellation and a lost reply, the local record is Cancelled but the outcome remains unknown. Original-attempt reconciliation must preserve a proved result and issue zero duplicate dispatches.

Provenance: pinned owner source, line 101; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#WA72-06`.


## Candidate 125: future-split facade boundary (NotRun)

This future execution interface catalogue keeps logical run identity, declared plan, historical execution and context observation, separate step/attempt and checkpoint evidence, requested admission and result records distinct. It is a descriptor surface, not authority, an execution mechanism or evidence of owner effect. Existing flat execution.rs remains the sole active implementation root; existing public paths are unchanged until a separately reviewed source change.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1239): attempts/mod.rs, checkpoints/mod.rs, execution.rs, execution_context.rs, execution_failure.rs, execution_identity.rs, execution_instance.rs, execution_plan.rs, execution_request.rs, execution_result.rs, execution_status.rs, runs/mod.rs, steps/mod.rs.

**Proposed file-specific acceptance (NotRun).** A synthetic run R1 refers to declared plan P1, step instance I1, separate attempts A1 and A2 and historical checkpoint C1. A1 has dispatch label without owner receipt, A2 outcome unknown. The facade lists distinct declaration and observation references without inferring run completion, changing the existing root, dispatching work or creating a new attempt.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the execution module surface contract for Automation `execution`. The planned target `src/execution/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 1239.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `attempts/`, `checkpoints/`, `execution.rs`, `execution_context.rs`, `execution_failure.rs`, `execution_identity.rs`, `execution_instance.rs`, `execution_plan.rs`, `execution_request.rs`, `execution_result.rs`, `execution_status.rs`, `runs/`, `steps/`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](execution.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
execution module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
