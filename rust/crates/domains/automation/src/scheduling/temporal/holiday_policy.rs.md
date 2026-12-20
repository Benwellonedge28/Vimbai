<!-- Scheduling / holiday policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped holiday policy administrative record or status rule. Carry holiday policy as an explicit scheduling / temporal record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No external action execution is within this companion.

# Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Carry holiday policy as an explicit scheduling / temporal record within approved scope, keeping planned, acknowledged and independently applied states separate. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
qualified trigger, clock and scoped approved schedule
   ↓
Scheduling / holiday policy
   ↓
Authorized internal review or read-only status consumer; source context: bounded task generation
~~~

# Scalability

No semantic limit is imposed on eligible holiday policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Carry holiday policy as an explicit scheduling / temporal record within approved scope, keeping planned, acknowledged and independently applied states separate. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
