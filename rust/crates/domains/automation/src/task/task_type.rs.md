# Ownership

This file owns the task type contract for Automation `task`. The planned target `src/task/task_type.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 670.

Exact repository placement verified against [pinned master](../../AUTOMATION-DESIGN.md) line 670 for `rust/crates/domains/automation/src/task/task_type.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Carry task type as an explicit task record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: Task type metadata distinguishes registered type references from unknown original labels; unknown does not activate fallback. This is an inert future companion only, with no source migration, active grant or dispatch.

# Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
task type
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible task type work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic review type and unknown legacy type round-trip distinctly; report unknown type and no action result.

Case trace: [l](../../AUTOMATION-ACCEPTANCE-163.md#l).

Apply [L](../../AUTOMATION-ACCEPTANCE-163.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
