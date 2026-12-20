<!-- Workflow uncertain outcome escalation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the uncertain outcome escalation contract for Workflow `escalations`. The planned target `src/escalations/uncertain_outcome_escalation.rs` appears in the pinned master at source line 1555.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Record exact meaning and original owner of uncertain outcome escalation; plans, delivery acknowledgments and durable owner results are not interchangeable.

# Integration

~~~text
authorized actor intent and scoped trigger occurrence
   ↓
Workflow uncertain outcome escalation contract
   ↓
qualified human tasks, schedules and inert reminders
~~~

# Scalability

No semantic limit is imposed on eligible uncertain outcome escalation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A timer replay arrives twice around a clock change. It creates at most one qualified review task, not an email, approval or completed downstream operation. Verify the uncertain outcome escalation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
