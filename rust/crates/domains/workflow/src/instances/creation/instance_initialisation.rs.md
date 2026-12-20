<!-- Instances / instance initialisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped instance initialisation administrative record or status rule. Carry instance initialisation as an explicit instances / creation record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No external action execution is within this companion.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Carry instance initialisation as an explicit instances / creation record within approved scope, keeping planned, acknowledged and independently applied states separate. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
authorized actor intent and scoped trigger occurrence
   ↓
Instances / instance initialisation
   ↓
Authorized internal review or read-only status consumer; source context: qualified human tasks, schedules and inert reminders
~~~

# Scalability

No semantic limit is imposed on eligible instance initialisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Carry instance initialisation as an explicit instances / creation record within approved scope, keeping planned, acknowledged and independently applied states separate. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
