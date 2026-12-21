<!-- Automation legacy task definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy task definition contract for Automation `task/legacy`. The planned target `src/task/legacy/legacy_task_definition.rs` appears in the pinned master at source line 681.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Preserve original legacy task definition and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

# Integration

~~~text
qualified trigger, clock and scoped approved schedule
   ↓
Automation legacy task definition contract
   ↓
bounded task generation
~~~

# Scalability

No semantic limit is imposed on eligible legacy task definition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A scheduled occurrence is replayed after downtime; produce one qualified pending task. Quiet or revoked scheduling does not create an approved downstream effect. Verify the legacy task definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
