# Ownership

This file owns the tasks / lifecycle module surface contract for Workflow `tasks/lifecycle`. The planned target `src/tasks/lifecycle/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 851.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Expose mapped local interfaces: `approve.rs`, `assign.rs`, `cancel.rs`, `claim.rs`, `complete.rs`, `create.rs`, `expire.rs`, `offer.rs`, `reassign.rs`, `reject.rs`, `release.rs`, `return_for_revision.rs`, `start.rs`, `submit.rs`, `suspend.rs`. Importing a module is inert and gives no execution authority.

Reopening creates a recorded lifecycle transition without deleting the original completed edition.

# Integration

```text
authorized actor intent and scoped trigger occurrence
   ↓
tasks / lifecycle module surface
   ↓
qualified human tasks, schedules and inert reminders
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible tasks / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Complete version 7 of an administrative checklist and reopen it for later review. Keep the historical completion and expose the new open cycle separately.

Original acceptance context: Apply [D](../../../WORKFLOW-ACCEPTANCE-163.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
