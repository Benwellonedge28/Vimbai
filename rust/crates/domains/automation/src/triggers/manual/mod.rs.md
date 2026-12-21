# Ownership

This file owns the triggers / manual module surface contract for Automation `triggers/manual`. The planned target `src/triggers/manual/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 815.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:815](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L815).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Expose mapped local interfaces: `authorised_trigger.rs`, `manual_trigger.rs`, `trigger_request.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly authorised_trigger.rs, manual_trigger.rs, trigger_request.rs. Manual request descriptor and historical review label are distinct from actual authorization or workflow start. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `authorised_trigger.rs.md`, `manual_trigger.rs.md`, `trigger_request.rs.md`.

# Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
triggers / manual module surface
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible triggers / manual module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Q1/v2 historical review v1, unresolved, no execution.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
