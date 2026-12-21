# Ownership

This file owns the notifications module surface contract for Workflow `notifications`. The planned target `src/notifications/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 2507.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Expose mapped local interfaces: `approval_request_notice.rs`, `compensation_notice.rs`, `deadline_notice.rs`, `escalation_notice.rs`, `notification_provider_binding.rs`, `notification_requirement.rs`, `process_completion_notice.rs`, `process_failure_notice.rs`, `recipient_binding.rs`, `task_assignment_notice.rs`, `template_reference.rs`. Importing a module is inert and gives no execution authority.

Expose scoped notice descriptions and verified owner receipts as separate records; no module operation sends a notice or changes business state.

# Integration

```text
authorized actor intent and scoped trigger occurrence
   ↓
notifications module surface
   ↓
qualified human tasks, schedules and inert reminders
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible notifications module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A completed process permits a notice draft; missing transport-owner receipt means no delivered status. A separate task-assignment draft cannot qualify a completion notice.

Original acceptance context: Apply [D](../../WORKFLOW-ACCEPTANCE-163.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
