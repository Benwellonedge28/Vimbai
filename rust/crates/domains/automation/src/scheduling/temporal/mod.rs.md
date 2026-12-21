# Ownership

This file owns the scheduling / temporal module surface contract for Automation `scheduling/temporal`. The planned target `src/scheduling/temporal/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 860.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:860](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L860).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Expose mapped local interfaces: `calendar_reference.rs`, `daylight_saving_policy.rs`, `effective_time.rs`, `execution_window.rs`, `holiday_policy.rs`, `timezone_reference.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: calendar_reference.rs, daylight_saving_policy.rs, effective_time.rs, execution_window.rs, holiday_policy.rs, timezone_reference.rs. Temporal profile metadata preserves calendar, zone, fold and execution-window declarations alongside explicit edition references. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `calendar_reference.rs.md`, `daylight_saving_policy.rs.md`, `effective_time.rs.md`, `execution_window.rs.md`, `holiday_policy.rs.md`, `timezone_reference.rs.md`.

# Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
scheduling / temporal module surface
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible scheduling / temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two configured window descriptors reference different calendar revisions; retain both and no scheduling.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
