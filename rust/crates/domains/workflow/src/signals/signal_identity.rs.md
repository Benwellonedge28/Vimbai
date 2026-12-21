# Ownership

This file owns the signal identity contract for Workflow `signals`. The planned target `src/signals/signal_identity.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 1471.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Keep signal identity as inert scoped observation or proposal. No independent execution, external communications or security activity follows from this value.

Separate source event and workflow signal identity under exact Book and original qualified producer; equal label is not identity.

# Integration

```text
authorized actor intent and scoped trigger occurrence
   ↓
signal identity
   ↓
qualified human tasks, schedules and inert reminders
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible signal identity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): S1 appears in two Books with different producer references. Preserve two scoped identity references and do not correlate either on local ID alone.

Original acceptance context: Apply [D](../../WORKFLOW-ACCEPTANCE-163.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
