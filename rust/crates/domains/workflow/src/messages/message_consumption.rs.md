# Ownership

This file owns the message consumption contract for Workflow `messages`. The planned target `src/messages/message_consumption.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 1487.

Exact repository placement verified against [pinned master](../../WORKFLOW-DESIGN.md) line 1487 for `rust/crates/domains/workflow/src/messages/message_consumption.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Carry message consumption as an explicit messages record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: Consumption record is historical evidence with exact message identity and consumer-scope reference; it is not a request to consume. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
authorized actor intent and scoped trigger occurrence
   ↓
message consumption
   ↓
qualified human tasks, schedules and inert reminders
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible message consumption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Recorded receipt R1 for M1 exists but consumption outcome absent; distinguish receipt from consumed observation.

Case trace: [d](../../WORKFLOW-ACCEPTANCE-163.md#d).

Apply [D](../../WORKFLOW-ACCEPTANCE-163.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
