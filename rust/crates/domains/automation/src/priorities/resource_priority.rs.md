<!-- Priorities / resource priority; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource priority contract for Automation `priorities`. The planned target `src/priorities/resource_priority.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1429.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No protected effect is executed here.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Carry resource priority as an explicit priorities record within approved scope, keeping planned, acknowledged and independently applied states separate. This is inert administrative evidence or status only. No action runs, no work is enqueued, and no protected outcome is inferred.

# Integration

~~~text
qualified trigger, clock and scoped approved schedule
   ↓
Priorities / resource priority
   ↓
bounded task generation
~~~

# Scalability

No semantic limit is imposed on eligible resource priority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/priorities/resource_priority.rs, use an isolated fixture for this contract: Carry resource priority as an explicit priorities record within approved scope, keeping planned, acknowledged and independently applied states separate. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
