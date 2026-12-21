# Ownership

This file owns the concurrency module surface contract for Workflow `concurrency`. The planned target `src/concurrency/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2078.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2078](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2078).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Expose mapped local interfaces: `approval_recording_guard.rs`, `branch_completion_guard.rs`, `cancellation_guard.rs`, `compensation_identity_guard.rs`, `conflict_classification.rs`, `dispatch_identity_guard.rs`, `expected_version.rs`, `fencing_binding.rs`, `instance_revision_guard.rs`, `join_activation_guard.rs`, `migration_guard.rs`, `operation_identity.rs`, `reconciliation_binding.rs`, `task_claim_guard.rs`, `task_completion_guard.rs`, `token_consumption_guard.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly approval_recording_guard.rs, branch_completion_guard.rs, cancellation_guard.rs, compensation_identity_guard.rs, conflict_classification.rs, dispatch_identity_guard.rs, expected_version.rs, fencing_binding.rs, instance_revision_guard.rs, join_activation_guard.rs, migration_guard.rs, operation_identity.rs, reconciliation_binding.rs, task_claim_guard.rs, task_completion_guard.rs, token_consumption_guard.rs. Historical claim, branch/join and revision evidence categories remain distinct from actual scheduling and ownership. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `approval_recording_guard.rs.md`, `branch_completion_guard.rs.md`, `cancellation_guard.rs.md`, `compensation_identity_guard.rs.md`, `conflict_classification.rs.md`, `dispatch_identity_guard.rs.md`, `expected_version.rs.md`, `fencing_binding.rs.md`, `instance_revision_guard.rs.md`, `join_activation_guard.rs.md`, `migration_guard.rs.md`, `operation_identity.rs.md`, `reconciliation_binding.rs.md`, `task_claim_guard.rs.md`, `task_completion_guard.rs.md`, `token_consumption_guard.rs.md`.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
concurrency module surface
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Expected B1,B2 observed B1,B3, incomplete; no join action.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
