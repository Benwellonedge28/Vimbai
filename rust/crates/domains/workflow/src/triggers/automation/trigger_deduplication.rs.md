# Ownership

This file owns the trigger deduplication contract for Workflow `triggers/automation`. The planned target `src/triggers/automation/trigger_deduplication.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1456.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1456](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1456).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Qualify trigger deduplication with approved clock/calendar and stable occurrence ID. Scheduling is intent, not consent, admission or downstream effect.

**File-specific invariant:** Deduplication observation retains original trigger and logical occurrence references, not actual event consumption or regenerated run. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorized actor intent and scoped trigger occurrence
   ↓
trigger deduplication
   ↓
qualified human tasks, schedules and inert reminders
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible trigger deduplication work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D](../../../WORKFLOW-ACCEPTANCE-163.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Same trigger label T1 has occurrences O1,O2 in distinct editions; preserve separate IDs, no actions.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#d`. This is design qualification only; execution and owner acceptance remain NotRun.
