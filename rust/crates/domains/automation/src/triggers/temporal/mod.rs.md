# Ownership

This file owns the triggers / temporal module surface contract for Automation `triggers/temporal`. The planned target `src/triggers/temporal/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 782.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:782](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L782).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Expose mapped local interfaces: `business_day_trigger.rs`, `calendar_trigger.rs`, `deadline_trigger.rs`, `interval_trigger.rs`, `recurring_trigger.rs`, `scheduled_trigger.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: business_day_trigger.rs, calendar_trigger.rs, deadline_trigger.rs, interval_trigger.rs, recurring_trigger.rs, scheduled_trigger.rs. Temporal trigger catalogue names declared scheduled, recurring, interval, deadline and calendar profiles separately from actual occurrences. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `business_day_trigger.rs.md`, `calendar_trigger.rs.md`, `deadline_trigger.rs.md`, `interval_trigger.rs.md`, `recurring_trigger.rs.md`, `scheduled_trigger.rs.md`.

# Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
triggers / temporal module surface
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible triggers / temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Scheduled trigger T1 and recurring T2 share display title but retain separate type labels; no task generated.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
