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


## Candidate 123: future-split facade boundary (NotRun)

This future orchestration interface catalogue keeps declared definition, plan and concrete observed instance references separate. Its sequential, parallel, conditional and distributed metadata descriptions do not initiate actions, invoke a remote system, change permission or establish an effect outcome. Existing flat orchestration.rs remains the only active root; its imports and public interfaces remain unchanged until a separate reviewed migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1260): conditional/mod.rs, distributed/mod.rs, orchestration_context.rs, orchestration_definition.rs, orchestration_instance.rs, orchestration_plan.rs, parallel/mod.rs, sequential/mod.rs.

**Proposed file-specific acceptance (NotRun).** An inert synthetic plan P1 has sequential dependency A→B, a parallel branch declaration B2 and conditional route R1; observed step outcome is absent and distributed participant catalogue record is metadata only. The facade retains these declarations with distinct category/identity fields, no action or outcome inferred.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the orchestration module surface contract for Workflow `orchestration`. The planned target `src/orchestration/mod.rs` appears in the [pinned master](../WORKFLOW-DESIGN.md) at source line 1260.

### Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

### Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. Expose mapped local interfaces: `conditional/`, `distributed/`, `orchestration_context.rs`, `orchestration_definition.rs`, `orchestration_instance.rs`, `orchestration_plan.rs`, `parallel/`, `sequential/`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](orchestration.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved exact scoped intent and qualified internal owner capability
   ↓
orchestration module surface
   ↓
step evidence and independent outcome reconciliation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible orchestration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `CapabilityDenied`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OperationId`, `InstanceId`, `StepId`, `ExpectedRevision`, `CapabilityRef`, `OwnerReceipt`, `OutcomeKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [E](../WORKFLOW-ACCEPTANCE-163.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
