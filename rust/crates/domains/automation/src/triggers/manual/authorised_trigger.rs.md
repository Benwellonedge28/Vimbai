# Ownership

This file owns the authorised trigger contract for Automation `triggers/manual`. The planned target `src/triggers/manual/authorised_trigger.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 817.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:817](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L817).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Qualify authorised trigger with approved clock/calendar and stable occurrence ID. Scheduling is intent, not consent, admission or downstream effect.

**File-specific invariant:** Manual trigger evidence descriptor retains original request identity and opaque historical acceptance reference separately from current permission and execution. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
authorised trigger
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible authorised trigger work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L](../../../AUTOMATION-ACCEPTANCE-163.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Q1/v2 has historical review ref v1, no current evidence. Report unresolved, no workflow started.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
