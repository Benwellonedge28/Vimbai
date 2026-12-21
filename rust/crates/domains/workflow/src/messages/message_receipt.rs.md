<!-- Messages / message receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the message receipt contract for Workflow `messages`. The planned target `src/messages/message_receipt.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 1489.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Record exact meaning and original owner of message receipt; plans, delivery acknowledgments and durable owner results are not interchangeable. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
authorized actor intent and scoped trigger occurrence
   ↓
Messages / message receipt
   ↓
qualified human tasks, schedules and inert reminders
~~~

# Scalability

No semantic limit is imposed on eligible message receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/messages/message_receipt.rs, use an isolated fixture for this contract: Record exact meaning and original owner of message receipt; plans, delivery acknowledgments and durable owner results are not interchangeable. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
