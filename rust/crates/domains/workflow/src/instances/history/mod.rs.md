<!-- Src Instances History module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named history module interfaces, including `instance_history.rs`, `instance_revision.rs`, `instance_snapshot.rs`, `instance_timeline.rs`. The pinned owner design declares `src/instances/history/mod.rs` at line 738.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate event observation, task assignment, acknowledgement, human decision and durable downstream effect. Deadline fires only under valid scoped policy and approved clock basis, duplicate occurrences do not create tasks twice. Escalation descriptors cannot notify or enlarge audience by themselves. Expose mapped local interfaces: `instance_checkpoint.rs`, `instance_history.rs`, `instance_revision.rs`, `instance_snapshot.rs`, `instance_timeline.rs`. Importing a module is inert and gives no execution authority. Expose each previously verified child interface only in its declared role: `instance_history.rs`, `instance_revision.rs`, `instance_snapshot.rs`, `instance_timeline.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized actor intent and scoped trigger occurrence
   ↓
Src Instances History module boundary
   ↓
qualified human tasks, schedules and inert reminders
~~~

# Scalability

No semantic limit is imposed on eligible instances / history module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OccurrenceDuplicate`, `TaskUnapproved`, `DeadlineUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `OccurrenceId`, `TaskId`, `ActorRef`, `EffectiveAt`, `Zone`, `InputRevision`, `TriggerKind`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A timer replay arrives twice around a clock change. It creates at most one qualified review task, not an email, approval or completed downstream operation. In a synthetic composition fixture, import each previously qualified child (`instance_history.rs`, `instance_revision.rs`, `instance_snapshot.rs`, `instance_timeline.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
