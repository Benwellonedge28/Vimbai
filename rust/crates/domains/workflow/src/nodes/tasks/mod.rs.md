# Ownership

This file owns the nodes / tasks module surface contract for Workflow `nodes/tasks`. The planned target `src/nodes/tasks/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 573.

Exact repository placement verified against [pinned master](../../../WORKFLOW-DESIGN.md) line 573 for `rust/crates/domains/workflow/src/nodes/tasks/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Expose mapped local interfaces: `approval_task.rs`, `human_task.rs`, `manual_task.rs`, `notification_task.rs`, `review_task.rs`, `service_task.rs`, `verification_task.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: approval_task.rs, human_task.rs, manual_task.rs, notification_task.rs, review_task.rs, service_task.rs, verification_task.rs. This node catalogue separates task categories from existing task instance observations. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `approval_task.rs.md`, `human_task.rs.md`, `manual_task.rs.md`, `notification_task.rs.md`, `review_task.rs.md`, `service_task.rs.md`, `verification_task.rs.md`.

# Integration

```text
qualified graph, scoped inputs and typed owner evidence
   ↓
nodes / tasks module surface
   ↓
deterministic transition admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible nodes / tasks module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A node descriptor with support for a service_task category and a human_task category lists distinct types without assigning or running either.

Case trace: [b](../../../WORKFLOW-ACCEPTANCE-163.md#b).

Apply [B](../../../WORKFLOW-ACCEPTANCE-163.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
